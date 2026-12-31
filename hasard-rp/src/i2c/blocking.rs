use super::*;

impl<'d> I2c<'d, Blocking> {
    /// Create a new driver instance in blocking mode.
    pub fn new_blocking<T: Instance>(
        _peri: Peri<'d, T>,
        scl: Peri<'d, impl SclPin<T>>,
        sda: Peri<'d, impl SdaPin<T>>,
        config: Config,
    ) -> Self {
        Self::new_inner(
            T::info(),
            Flex::new_unconfigured(scl),
            Flex::new_unconfigured(sda),
            config,
        )
    }
}

impl<'d, M: Mode> I2c<'d, M> {
    pub(super) fn new_inner(info: &'static Info, mut scl: Flex<'d>, mut sda: Flex<'d>, config: Config) -> Self {
        let reset = (info.reset)();
        crate::reset::reset(reset);
        crate::reset::unreset_wait(reset);

        // Configure SCL & SDA pins
        set_up_i2c_pin(&mut scl, config.scl_pullup);
        set_up_i2c_pin(&mut sda, config.sda_pullup);

        let mut me = Self {
            info,
            phantom: PhantomData,
            scl,
            sda,
            timeout: config.timeout,
        };

        if let Err(e) = me.set_config_inner(&config) {
            panic!("Error configuring i2c: {:?}", e);
        }

        me
    }

    pub(super) fn set_config_inner(&mut self, config: &Config) -> Result<(), ConfigError> {
        if config.frequency.0 > 1_000_000 {
            return Err(ConfigError::FrequencyTooHigh);
        }

        self.timeout = config.timeout;

        let p = self.info.regs;

        p.ic_enable().write(|w| w.set_enable(false));
        self.wait_ic_en_clear();

        // Configure baudrate

        // There are some subtleties to I2C timing which we are completely
        // ignoring here See:
        // https://github.com/raspberrypi/pico-sdk/blob/bfcbefafc5d2a210551a4d9d80b4303d4ae0adf7/src/rp2_common/hardware_i2c/i2c.c#L69
        let clk_base = crate::clocks::clk_peri_freq();

        let period = (clk_base + config.frequency.0 / 2) / config.frequency.0;
        let lcnt = period * 3 / 5; // spend 3/5 (60%) of the period low
        let hcnt = period - lcnt; // and 2/5 (40%) of the period high

        // Check for out-of-range divisors:
        if hcnt > 0xffff || lcnt > 0xffff {
            return Err(ConfigError::ClockTooFast);
        }
        if hcnt < 8 || lcnt < 8 {
            return Err(ConfigError::ClockTooSlow);
        }

        // Per I2C-bus specification a device in standard or fast mode must
        // internally provide a hold time of at least 300ns for the SDA
        // signal to bridge the undefined region of the falling edge of SCL.
        // A smaller hold time of 120ns is used for fast mode plus.
        let sda_tx_hold_count = if config.frequency.0 < 1_000_000 {
            // sda_tx_hold_count = clk_base [cycles/s] * 300ns * (1s /
            // 1e9ns) Reduce 300/1e9 to 3/1e7 to avoid numbers that don't
            // fit in uint. Add 1 to avoid division truncation.
            ((clk_base * 3) / 10_000_000) + 1
        } else {
            // fast mode plus requires a clk_base > 32MHz
            if clk_base <= 32_000_000 {
                return Err(ConfigError::ClockTooSlow);
            }

            // sda_tx_hold_count = clk_base [cycles/s] * 120ns * (1s /
            // 1e9ns) Reduce 120/1e9 to 3/25e6 to avoid numbers that don't
            // fit in uint. Add 1 to avoid division truncation.
            ((clk_base * 3) / 25_000_000) + 1
        };

        if sda_tx_hold_count > lcnt - 2 {
            return Err(ConfigError::ClockTooSlow);
        }

        p.ic_fs_scl_hcnt().write(|w| w.set_ic_fs_scl_hcnt(hcnt as u16));
        p.ic_fs_scl_lcnt().write(|w| w.set_ic_fs_scl_lcnt(lcnt as u16));
        p.ic_fs_spklen()
            .write(|w| w.set_ic_fs_spklen(if lcnt < 16 { 1 } else { (lcnt / 16) as u8 }));
        p.ic_sda_hold()
            .modify(|w| w.set_ic_sda_tx_hold(sda_tx_hold_count as u16));

        p.ic_enable().write(|w| w.set_enable(true));

        Ok(())
    }

    fn is_scl_low(&self) -> bool {
        self.scl.is_low()
    }

    fn is_sda_low(&self) -> bool {
        self.sda.is_low()
    }

    pub(super) fn setup(&mut self, addr: Address, ignore_lockup: bool) -> Result<(), Error> {
        addr.check()?;

        let ten_bit = addr.is_ten_bit();

        let p = self.info.regs;
        p.ic_enable().write(|w| w.set_enable(false));

        // IC_TAR and IC_CON only change while disabled; a timed out transfer may still be shutting down.
        if !self.wait_ic_en_clear() {
            return Err(Error::Timeout);
        }
        // Discard the abort a cancelled or timed out transfer latched while shutting down.
        self.read_and_clear_abort_reason().ok();

        if !ignore_lockup {
            if self.is_sda_low() {
                return Err(Error::SDAHeldLow);
            }
            if self.is_scl_low() {
                return Err(Error::SCLHeldLow);
            }
        }

        p.ic_con().modify(|w| w.set_ic_10bitaddr_master(ten_bit));
        p.ic_tar().write(|w| w.set_ic_tar(addr.value()));
        p.ic_enable().write(|w| w.set_enable(true));
        Ok(())
    }

    /// calc time to tx one byte (9 SCL periods).
    pub(super) fn byte_time(&self) -> Duration {
        let p = self.info.regs;
        let period = u64::from(p.ic_fs_scl_hcnt().read().ic_fs_scl_hcnt())
            + u64::from(p.ic_fs_scl_lcnt().read().ic_fs_scl_lcnt());
        Duration::from_micros(9 * period * 1_000_000 / u64::from(crate::clocks::clk_peri_freq()))
    }

    pub(super) fn settle_timeout(&self) -> Timeout {
        Timeout::new(self.byte_time() * 2)
    }

    pub(super) fn wait_ic_en_clear(&self) -> bool {
        let timeout = self.settle_timeout();
        while self.info.regs.ic_enable_status().read().ic_en() {
            if timeout.expired() {
                return false;
            }
        }
        true
    }

    /// Check deadline and abort/release bus on timeout.
    pub(super) fn check_timeout(&mut self, timeout: Timeout) -> Result<(), Error> {
        if !timeout.expired() {
            return Ok(());
        }

        // timed out, abort and release bus.
        let p = self.info.regs;
        p.ic_enable().write(|w| {
            w.set_abort(true);
            w.set_enable(true);
        });
        // wait for abort to take effect.
        let settle = self.settle_timeout();
        while p.ic_enable().read().abort() && !settle.expired() {}
        // disable.
        p.ic_enable().write(|w| w.set_enable(false));
        // wait for disable to take effect.
        self.wait_ic_en_clear();
        self.read_and_clear_abort_reason().ok();
        Err(Error::Timeout)
    }

    /// Disable the controller and wait until it releases the bus
    pub(super) async fn wait_disabled(&self) -> Result<(), Error> {
        let p = self.info.regs;
        p.ic_enable().write(|w| w.set_enable(false));

        // One byte (9 SCL periods) may still be in flight, plus a stretched clock.
        let timeout = self.settle_timeout();
        while p.ic_enable_status().read().ic_en() {
            // A slave stretching the clock may still timeout.
            if timeout.expired() {
                return Err(Error::Timeout);
            }
            Timer::after_micros(10).await;
        }
        Ok(())
    }

    pub(super) async fn setup_with_recovery(&mut self, addr: Address) -> Result<(), Error> {
        // wait for bus to be released.
        self.wait_disabled().await?;
        let setup_result = self.setup(addr, false);
        if setup_result == Err(Error::SDAHeldLow) {
            #[cfg(feature = "defmt")]
            defmt::warn!("SDA held low, attempting recovery");
            // Cancel safety. The closure can't borrow the `Flex`es while the code below uses them,
            // so it works on the pin numbers.
            let (scl, sda) = (self.scl.pin_number(), self.sda.pin_number());
            let on_drop = DropGuard::new((), move |()| {
                // Set back to i2c mode
                scl.gpio().ctrl().modify(|w| w.set_funcsel(I2C_FUNCSEL));
                sda.gpio().ctrl().modify(|w| w.set_funcsel(I2C_FUNCSEL));
            });

            // Set low and flip between input for high and output for low
            self.scl.set_low();
            self.sda.set_low();
            self.scl.set_as_input(); // High
            self.sda.set_as_input(); // High
            // Switch to sio mode
            self.scl.set_function(SIO_FUNCSEL);
            self.sda.set_function(SIO_FUNCSEL);
            // Attempt automatic recovery
            for _ in 0..9 {
                self.scl.set_as_output(); // Low
                Timer::after_micros(5).await;
                self.scl.set_as_input(); // High
                Timer::after_micros(5).await;
                if !self.is_sda_low() {
                    // Recovery successful
                    #[cfg(feature = "defmt")]
                    defmt::warn!("SDA recovered");
                    break;
                }
            }
            if !self.is_sda_low() {
                // Send a stop
                self.sda.set_as_output(); // Low
                Timer::after_micros(5).await;
                self.sda.set_as_input(); // High
                Timer::after_micros(5).await;
            }
            // Reset gpio config
            drop(on_drop);

            self.read_and_clear_abort_reason().ok();
            self.setup(addr, false)
        } else {
            setup_result
        }
    }

    #[inline]
    pub(super) fn tx_fifo_full(&self) -> bool {
        self.tx_fifo_capacity() == 0
    }

    #[inline]
    pub(super) fn tx_fifo_capacity(&self) -> u8 {
        let p = self.info.regs;
        FIFO_SIZE - p.ic_txflr().read().txflr()
    }

    #[inline]
    pub(super) fn rx_fifo_len(&self) -> u8 {
        let p = self.info.regs;
        p.ic_rxflr().read().rxflr()
    }

    pub(super) fn read_and_clear_abort_reason(&mut self) -> Result<(), Error> {
        let p = self.info.regs;
        let abort_reason = p.ic_tx_abrt_source().read();
        if abort_reason.0 != 0 {
            // Note clearing the abort flag also clears the reason, and this
            // instance of flag is clear-on-read! Note also the
            // IC_CLR_TX_ABRT register always reads as 0.
            p.ic_clr_tx_abrt().read();

            let reason = if abort_reason.abrt_7b_addr_noack()
                | abort_reason.abrt_10addr1_noack()
                | abort_reason.abrt_10addr2_noack()
            {
                AbortReason::NoAcknowledge
            } else if abort_reason.arb_lost() {
                AbortReason::ArbitrationLoss
            } else {
                AbortReason::Other(abort_reason.0)
            };

            Err(Error::Abort(reason))
        } else {
            Ok(())
        }
    }

    pub(super) fn read_blocking_internal(
        &mut self,
        read: &mut [u8],
        restart: bool,
        send_stop: bool,
    ) -> Result<(), Error> {
        let timeout = Timeout::new(self.timeout);

        if read.is_empty() {
            return Err(Error::InvalidReadBufferLength);
        }

        let p = self.info.regs;
        let lastindex = read.len() - 1;
        for (i, byte) in read.iter_mut().enumerate() {
            let first = i == 0;
            let last = i == lastindex;

            // wait until there is space in the FIFO to write the next byte
            while self.tx_fifo_full() {
                self.check_timeout(timeout)?;
            }

            p.ic_data_cmd().write(|w| {
                w.set_restart(restart && first);
                w.set_stop(send_stop && last);

                w.set_cmd(true);
            });

            while self.rx_fifo_len() == 0 {
                self.check_timeout(timeout)?;
                self.read_and_clear_abort_reason()?;
            }

            *byte = p.ic_data_cmd().read().dat();
        }

        Ok(())
    }

    pub(super) fn write_blocking_internal(&mut self, write: &[u8], send_stop: bool) -> Result<(), Error> {
        let timeout = Timeout::new(self.timeout);

        if write.is_empty() {
            return Err(Error::InvalidWriteBufferLength);
        }

        let p = self.info.regs;

        for (i, byte) in write.iter().enumerate() {
            let last = i == write.len() - 1;

            p.ic_data_cmd().write(|w| {
                w.set_stop(send_stop && last);
                w.set_dat(*byte);
            });

            // Wait until the transmission of the address/data from the
            // internal shift register has completed. For this to function
            // correctly, the TX_EMPTY_CTRL flag in IC_CON must be set. The
            // TX_EMPTY_CTRL flag was set in i2c_init.
            while !p.ic_raw_intr_stat().read().tx_empty() {
                self.check_timeout(timeout)?;
            }

            let mut abort_reason = self.read_and_clear_abort_reason();

            if abort_reason.is_err() || (send_stop && last) {
                // If the transaction was aborted or if it completed
                // successfully wait until the STOP condition has occurred.

                while !p.ic_raw_intr_stat().read().stop_det() {
                    self.check_timeout(timeout)?;
                }

                p.ic_clr_stop_det().read();

                // Recheck abort, may be triggered while waiting.
                if abort_reason.is_ok() {
                    abort_reason = self.read_and_clear_abort_reason();
                }
            }

            // Note the hardware issues a STOP automatically on an abort
            // condition. Note also the hardware clears RX FIFO as well as
            // TX on abort, because we set hwparam
            // IC_AVOID_RX_FIFO_FLUSH_ON_TX_ABRT to 0.
            abort_reason?;
        }
        Ok(())
    }

    // =========================
    // Blocking public API
    // =========================

    /// Read from address into buffer blocking caller until done.
    pub fn blocking_read(&mut self, address: impl Into<Address>, read: &mut [u8]) -> Result<(), Error> {
        self.setup(address.into(), true)?;
        self.read_blocking_internal(read, true, true)
        // Automatic Stop
    }

    /// Write to address from buffer blocking caller until done.
    pub fn blocking_write(&mut self, address: impl Into<Address>, write: &[u8]) -> Result<(), Error> {
        self.setup(address.into(), true)?;
        self.write_blocking_internal(write, true)
    }

    /// Write to address from bytes and read from address into buffer blocking caller until done.
    pub fn blocking_write_read(
        &mut self,
        address: impl Into<Address>,
        write: &[u8],
        read: &mut [u8],
    ) -> Result<(), Error> {
        self.setup(address.into(), true)?;
        self.write_blocking_internal(write, false)?;
        self.read_blocking_internal(read, true, true)
        // Automatic Stop
    }

    /// Execute a sequence of operations as a single I2C transaction, blocking caller until done.
    pub fn blocking_transaction(
        &mut self,
        address: impl Into<Address>,
        operations: &mut [Operation<'_>],
    ) -> Result<(), Error> {
        if operations.is_empty() {
            return Ok(());
        }
        check_operations(operations)?;

        self.setup(address.into(), false)?;
        for i in 0..operations.len() {
            let last = i == operations.len() - 1;
            match &mut operations[i] {
                Operation::Read(buf) => self.read_blocking_internal(buf, false, last)?,
                Operation::Write(buf) => self.write_blocking_internal(buf, last)?,
            }
        }
        Ok(())
    }
}
