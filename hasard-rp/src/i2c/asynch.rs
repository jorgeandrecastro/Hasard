use super::*;

pub(super) async fn with_timeout(
    timeout: Duration,
    f: impl future::Future<Output = Result<(), Error>>,
) -> Result<(), Error> {
    hasard_time::with_timeout(timeout, f)
        .await
        .unwrap_or(Err(Error::Timeout))
}

impl<'d> I2c<'d, Async> {
    /// Create a new driver instance in async mode.
    pub fn new<T: Instance>(
        _peri: Peri<'d, T>,
        scl: Peri<'d, impl SclPin<T>>,
        sda: Peri<'d, impl SdaPin<T>>,
        _irq: impl Binding<T::Interrupt, InterruptHandler<T>>,
        config: Config,
    ) -> Self {
        let info = T::info();
        let i2c = Self::new_inner(info, Flex::new_unconfigured(scl), Flex::new_unconfigured(sda), config);

        let r = info.regs;

        // mask everything initially
        r.ic_intr_mask().write_value(i2c::regs::IcIntrMask(0));
        T::Interrupt::unpend();
        unsafe { T::Interrupt::enable() };

        i2c
    }

    /// Calls `f` to check if we are ready or not.
    /// If not, `g` is called once(to eg enable the required interrupts).
    /// The waker will always be registered prior to calling `f`.
    async fn wait_on<F, U, G>(&mut self, mut f: F, mut g: G) -> U
    where
        F: FnMut(&mut Self) -> Poll<U>,
        G: FnMut(&mut Self),
    {
        future::poll_fn(|cx| {
            // Register prior to checking the condition
            self.info.waker.register(cx.waker());
            let r = f(self);

            if r.is_pending() {
                g(self);
            }
            r
        })
        .await
    }

    async fn read_async_internal(&mut self, buffer: &mut [u8], restart: bool, send_stop: bool) -> Result<(), Error> {
        with_timeout(self.timeout, self.read_async_inner(buffer, restart, send_stop)).await
    }

    async fn read_async_inner(&mut self, buffer: &mut [u8], restart: bool, send_stop: bool) -> Result<(), Error> {
        if buffer.is_empty() {
            return Err(Error::InvalidReadBufferLength);
        }

        let p = self.info.regs;

        let mut remaining = buffer.len();
        let mut remaining_queue = buffer.len();

        let mut abort_reason = Ok(());

        // Cancel-safety
        let on_drop = DropGuard::new((), |()| {
            // Abort
            p.ic_enable().write(|w| {
                w.set_abort(true);
                w.set_enable(true);
            });
        });

        while remaining > 0 {
            // Waggle SCK - basically the same as write
            let tx_fifo_space = self.tx_fifo_capacity();
            let mut batch = 0;

            debug_assert!(remaining_queue > 0);

            for _ in 0..remaining_queue.min(tx_fifo_space as usize) {
                remaining_queue -= 1;
                let last = remaining_queue == 0;
                batch += 1;

                p.ic_data_cmd().write(|w| {
                    w.set_restart(restart && remaining_queue == buffer.len() - 1);
                    w.set_stop(last && send_stop);
                    w.set_cmd(true);
                });
            }

            // We've either run out of txfifo or just plain finished setting up
            // the clocks for the message - either way we need to wait for rx
            // data.

            debug_assert!(batch > 0);
            let res = self
                .wait_on(
                    |me| {
                        let rxfifo = me.rx_fifo_len();
                        if let Err(abort_reason) = me.read_and_clear_abort_reason() {
                            Poll::Ready(Err(abort_reason))
                        } else if rxfifo >= batch {
                            Poll::Ready(Ok(rxfifo))
                        } else {
                            Poll::Pending
                        }
                    },
                    |_me| {
                        // Set the read threshold to the number of bytes we're
                        // expecting so we don't get spurious interrupts.
                        p.ic_rx_tl().write(|w| w.set_rx_tl(batch - 1));

                        p.ic_intr_mask().modify(|w| {
                            w.set_m_rx_full(true);
                            w.set_m_tx_abrt(true);
                        });
                    },
                )
                .await;

            match res {
                Err(reason) => {
                    abort_reason = Err(reason);
                    break;
                }
                Ok(rxfifo) => {
                    // Fetch things from rx fifo. We're assuming we're the only
                    // rxfifo reader, so nothing else can take things from it.
                    let rxbytes = (rxfifo as usize).min(remaining);
                    let received = buffer.len() - remaining;
                    for b in &mut buffer[received..received + rxbytes] {
                        *b = p.ic_data_cmd().read().dat();
                    }
                    remaining -= rxbytes;
                }
            };
        }

        let res = self.wait_stop_det(abort_reason, send_stop).await;
        DropGuard::dismiss(on_drop);
        res
    }

    async fn write_async_internal(
        &mut self,
        bytes: impl IntoIterator<Item = u8>,
        send_stop: bool,
    ) -> Result<(), Error> {
        with_timeout(self.timeout, self.write_async_inner(bytes, send_stop)).await
    }

    async fn write_async_inner(&mut self, bytes: impl IntoIterator<Item = u8>, send_stop: bool) -> Result<(), Error> {
        let p = self.info.regs;

        let mut bytes = bytes.into_iter().peekable();
        if bytes.peek().is_none() {
            return Err(Error::InvalidWriteBufferLength);
        }

        // Cancel-safety
        let on_drop = DropGuard::new((), |()| {
            // Abort
            p.ic_enable().write(|w| {
                w.set_abort(true);
                w.set_enable(true);
            });
        });

        let res = 'xmit: loop {
            let tx_fifo_space = self.tx_fifo_capacity();

            for _ in 0..tx_fifo_space {
                if let Some(byte) = bytes.next() {
                    let last = bytes.peek().is_none();

                    p.ic_data_cmd().write(|w| {
                        w.set_stop(last && send_stop);
                        w.set_cmd(false);
                        w.set_dat(byte);
                    });
                } else {
                    break 'xmit Ok(());
                }
            }

            let res = self
                .wait_on(
                    |me| {
                        if let abort_reason @ Err(_) = me.read_and_clear_abort_reason() {
                            Poll::Ready(abort_reason)
                        } else if !me.tx_fifo_full() {
                            // resume if there's any space free in the tx fifo
                            Poll::Ready(Ok(()))
                        } else {
                            Poll::Pending
                        }
                    },
                    |_me| {
                        // Set tx "free" threshold a little high so that we get
                        // woken before the fifo completely drains to minimize
                        // transfer stalls.
                        p.ic_tx_tl().write(|w| w.set_tx_tl(1));

                        p.ic_intr_mask().modify(|w| {
                            w.set_m_tx_empty(true);
                            w.set_m_tx_abrt(true);
                        })
                    },
                )
                .await;
            if res.is_err() {
                break res;
            }
        };

        let res = self.wait_stop_det(res, send_stop).await;
        DropGuard::dismiss(on_drop);
        res
    }

    /// Helper to wait for a stop bit, for both tx and rx. If we had an abort,
    /// then we'll get a hardware-generated stop, otherwise wait for a stop if
    /// we're expecting it.
    ///
    /// Also handles an abort which arises while processing the tx fifo.
    async fn wait_stop_det(&mut self, had_abort: Result<(), Error>, do_stop: bool) -> Result<(), Error> {
        if had_abort.is_err() || do_stop {
            let p = self.info.regs;

            let had_abort2 = self
                .wait_on(
                    |me| {
                        // We could see an abort while processing fifo backlog,
                        // so handle it here.
                        let abort = me.read_and_clear_abort_reason();
                        if had_abort.is_ok() && abort.is_err() {
                            Poll::Ready(abort)
                        } else if p.ic_raw_intr_stat().read().stop_det() {
                            Poll::Ready(Ok(()))
                        } else {
                            Poll::Pending
                        }
                    },
                    |_me| {
                        p.ic_intr_mask().modify(|w| {
                            w.set_m_stop_det(true);
                            w.set_m_tx_abrt(true);
                        });
                    },
                )
                .await;
            p.ic_clr_stop_det().read();

            had_abort.and(had_abort2)
        } else {
            had_abort
        }
    }

    /// Read from address into buffer.
    pub async fn read(&mut self, address: impl Into<Address>, read: &mut [u8]) -> Result<(), Error> {
        self.setup_with_recovery(address.into()).await?;
        self.read_async_internal(read, true, true).await
    }

    /// Write to address from buffer.
    pub async fn write(&mut self, address: impl Into<Address>, write: &[u8]) -> Result<(), Error> {
        self.setup_with_recovery(address.into()).await?;
        self.write_async_internal(write.iter().copied(), true).await
    }

    /// Write to address from bytes and read from address into buffer.
    pub async fn write_read(
        &mut self,
        address: impl Into<Address>,
        write: &[u8],
        read: &mut [u8],
    ) -> Result<(), Error> {
        self.setup_with_recovery(address.into()).await?;
        self.write_async_internal(write.iter().copied(), false).await?;
        self.read_async_internal(read, true, true).await
    }

    /// Execute a sequence of operations as a single I2C transaction.
    pub async fn transaction(
        &mut self,
        address: impl Into<Address>,
        operations: &mut [Operation<'_>],
    ) -> Result<(), Error> {
        if operations.is_empty() {
            return Ok(());
        }
        check_operations(operations)?;

        self.setup_with_recovery(address.into()).await?;

        let mut iterator = operations.iter_mut();
        while let Some(op) = iterator.next() {
            let last = iterator.len() == 0;
            match op {
                Operation::Read(buffer) => self.read_async_internal(buffer, false, last).await?,
                Operation::Write(buffer) => self.write_async_internal(buffer.iter().copied(), last).await?,
            }
        }
        Ok(())
    }
}
