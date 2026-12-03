//! Blocking I2C master support for ESP32-C3.

use embedded_hal_1::i2c::{ErrorKind, ErrorType, I2c, Operation};
use embedded_hal_async::i2c::I2c as AsyncI2c;

use crate::pac;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Config {
    pub frequency: u32,
}

impl Default for Config {
    fn default() -> Self {
        Self { frequency: 100_000 }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    Bus,
    Arbitration,
    Acknowledge,
    Timeout,
}

impl embedded_hal_1::i2c::Error for Error {
    fn kind(&self) -> ErrorKind {
        match self {
            Error::Bus => ErrorKind::Bus,
            Error::Arbitration => ErrorKind::ArbitrationLoss,
            Error::Acknowledge => ErrorKind::NoAcknowledge(
                embedded_hal_1::i2c::NoAcknowledgeSource::Unknown,
            ),
            Error::Timeout => ErrorKind::Other,
        }
    }
}

pub struct I2c0 {}

impl I2c0 {
    pub fn new(scl: u8, sda: u8, config: Config) -> Result<Self, Error> {
        assert!(scl < 22 && sda < 22, "ESP32-C3 GPIO pins must be 0 through 21");
        assert!(scl != sda, "I2C SCL and SDA must use different pins");
        assert!(config.frequency >= 1_000 && config.frequency <= 400_000);

        let system = unsafe { pac::SYSTEM::steal() };
        system.perip_clk_en0().modify(|_, w| w.i2c_ext0_clk_en().set_bit());
        system.perip_rst_en0().modify(|_, w| w.i2c_ext0_rst().set_bit());
        system.perip_rst_en0().modify(|_, w| w.i2c_ext0_rst().clear_bit());

        let i2c = unsafe { pac::I2C0::steal() };
        i2c.ctr().write(|w| {
            w.sda_force_out().open_drain();
            w.scl_force_out().open_drain();
            w.ms_mode().set_bit();
            w.arbitration_en().set_bit();
            w.clk_en().set_bit();
            w
        });

        let source = 40_000_000u32;
        let half_cycle = source / config.frequency / 2;
        let scl_high = half_cycle / 2 + 2;
        let scl_wait_high = half_cycle - scl_high;
        let sda_hold = half_cycle / 2;
        let sda_sample = half_cycle / 2 - 1;

        i2c.clk_conf().write(|w| unsafe {
            w.sclk_sel().clear_bit();
            w.sclk_div_num().bits(0);
            w.sclk_active().set_bit();
            w
        });
        i2c.scl_low_period().write(|w| unsafe { w.scl_low_period().bits((half_cycle - 1) as u16) });
        i2c.scl_high_period().write(|w| unsafe {
            w.scl_high_period().bits(scl_high as u16);
            w.scl_wait_high_period().bits(scl_wait_high as u8);
            w
        });
        i2c.sda_hold().write(|w| unsafe { w.time().bits(sda_hold as u16) });
        i2c.sda_sample().write(|w| unsafe { w.time().bits(sda_sample as u16) });
        i2c.scl_start_hold().write(|w| unsafe { w.time().bits((half_cycle - 1) as u16) });
        i2c.scl_rstart_setup().write(|w| unsafe { w.time().bits(half_cycle as u16) });
        i2c.scl_stop_setup().write(|w| unsafe { w.time().bits(half_cycle as u16) });
        i2c.scl_stop_hold().write(|w| unsafe { w.time().bits(half_cycle as u16) });

        i2c.filter_cfg().write(|w| unsafe {
            w.scl_filter_en().set_bit();
            w.sda_filter_en().set_bit();
            w.scl_filter_thres().bits(7);
            w.sda_filter_thres().bits(7);
            w
        });

        let io_mux = unsafe { pac::IO_MUX::steal() };
        for pin in [scl, sda] {
            io_mux.gpio(pin as usize).modify(|_, w| unsafe {
                w.fun_ie().set_bit();
                w.fun_wpu().set_bit();
                w.mcu_sel().bits(1);
                w
            });
        }

        let gpio = unsafe { pac::GPIO::steal() };
        gpio.func_in_sel_cfg(45).write(|w| unsafe { w.in_sel().bits(scl) });
        gpio.func_in_sel_cfg(44).write(|w| unsafe { w.in_sel().bits(sda) });
        gpio.func_out_sel_cfg(scl as usize).write(|w| unsafe {
            w.out_sel().bits(53);
            w.oen_sel().clear_bit();
            w
        });
        gpio.func_out_sel_cfg(sda as usize).write(|w| unsafe {
            w.out_sel().bits(54);
            w.oen_sel().clear_bit();
            w
        });

        Ok(Self {})
    }

    fn i2c() -> pac::I2C0 {
        unsafe { pac::I2C0::steal() }
    }

    fn wait_commands(&mut self) -> Result<(), Error> {
        for _ in 0..1_000_000 {
            let i2c = Self::i2c();
            let raw = i2c.int_raw().read();
            if raw.trans_complete().bit_is_set() {
                i2c.int_clr().write(|w| w.trans_complete().clear_bit_by_one());
                if raw.nack().bit_is_set() {
                    i2c.int_clr().write(|w| w.nack().clear_bit_by_one());
                    return Err(Error::Acknowledge);
                }
                if raw.arbitration_lost().bit_is_set() {
                    i2c.int_clr().write(|w| w.arbitration_lost().clear_bit_by_one());
                    return Err(Error::Arbitration);
                }
                if raw.time_out().bit_is_set() {
                    i2c.int_clr().write(|w| w.time_out().clear_bit_by_one());
                    return Err(Error::Timeout);
                }
                return Ok(());
            }
            if raw.nack().bit_is_set() {
                i2c.int_clr().write(|w| {
                    w.nack().clear_bit_by_one();
                    w
                });
                return Err(Error::Acknowledge);
            }
            if raw.arbitration_lost().bit_is_set() {
                i2c.int_clr().write(|w| w.arbitration_lost().clear_bit_by_one());
                return Err(Error::Arbitration);
            }
            if raw.time_out().bit_is_set() {
                i2c.int_clr().write(|w| w.time_out().clear_bit_by_one());
                return Err(Error::Timeout);
            }
        }
        Err(Error::Timeout)
    }

    fn reset_commands(&mut self) {
        let i2c = Self::i2c();
        for command in 0..8 {
            i2c.comd(command).write(|w| unsafe { w.byte_num().bits(0) });
        }
        i2c.int_clr().write(|w| w.trans_complete().clear_bit_by_one());
    }

    fn write_address(&mut self, address: u8, read: bool) -> Result<(), Error> {
        let i2c = Self::i2c();
        let byte = (address << 1) | u8::from(read);
        i2c.data().write(|w| unsafe { w.fifo_rdata().bits(byte) });
        i2c.comd(0).write(|w| unsafe {
            w.byte_num().bits(1);
            w.ack_check_en().set_bit();
            w.opcode().write();
            w
        });
        i2c.ctr().modify(|_, w| w.trans_start().set_bit());
        self.wait_commands()
    }
}

impl ErrorType for I2c0 {
    type Error = Error;
}

impl I2c for I2c0 {
    fn read(&mut self, address: u8, read: &mut [u8]) -> Result<(), Error> {
        if read.is_empty() {
            return Ok(());
        }
        self.reset_commands();
        self.write_address(address, true)?;
        let i2c = Self::i2c();
        i2c.comd(1).write(|w| unsafe {
            w.byte_num().bits(read.len().min(255) as u8);
            w.ack_check_en().clear_bit();
            w.ack_value().set_bit();
            w.opcode().read();
            w
        });
        i2c.comd(2).write(|w| w.opcode().stop());
        i2c.ctr().modify(|_, w| w.trans_start().set_bit());
        self.wait_commands()?;
        for byte in read.iter_mut() {
            *byte = i2c.data().read().fifo_rdata().bits();
        }
        Ok(())
    }

    fn write(&mut self, address: u8, write: &[u8]) -> Result<(), Error> {
        if write.len() > 192 {
            return Err(Error::Bus);
        }
        self.reset_commands();
        self.write_address(address, false)?;
        if write.is_empty() {
            let i2c = Self::i2c();
            i2c.comd(1).write(|w| w.opcode().stop());
            i2c.ctr().modify(|_, w| w.trans_start().set_bit());
            return self.wait_commands();
        }

        for (chunk_index, chunk) in write.chunks(32).enumerate() {
            let i2c = Self::i2c();
            for byte in chunk {
                i2c.data().write(|w| unsafe { w.fifo_rdata().bits(*byte) });
            }
            i2c.comd(chunk_index + 1).write(|w| unsafe {
                w.byte_num().bits(chunk.len() as u8);
                w.ack_check_en().set_bit();
                w.opcode().write();
                w
            });
            i2c.ctr().modify(|_, w| w.trans_start().set_bit());
            self.wait_commands()?;
        }

        let i2c = Self::i2c();
        i2c.comd(7).write(|w| w.opcode().stop());
        i2c.ctr().modify(|_, w| w.trans_start().set_bit());
        self.wait_commands()
    }

    fn write_read(
        &mut self,
        address: u8,
        write: &[u8],
        read: &mut [u8],
    ) -> Result<(), Error> {
        <I2c0 as I2c>::write(self, address, write)?;
        if read.is_empty() {
            return Ok(());
        }
        <I2c0 as I2c>::read(self, address, read)
    }

    fn transaction(
        &mut self,
        address: u8,
        operations: &mut [Operation<'_>],
    ) -> Result<(), Error> {
        for operation in operations {
            match operation {
                Operation::Read(read) => <I2c0 as I2c>::read(self, address, read)?,
                Operation::Write(write) => <I2c0 as I2c>::write(self, address, write)?,
            }
        }
        Ok(())
    }
}

impl AsyncI2c for I2c0 {
    async fn read(&mut self, address: u8, read: &mut [u8]) -> Result<(), Error> {
        <I2c0 as I2c>::read(self, address, read)
    }

    async fn write(&mut self, address: u8, write: &[u8]) -> Result<(), Error> {
        <I2c0 as I2c>::write(self, address, write)
    }

    async fn write_read(
        &mut self,
        address: u8,
        write: &[u8],
        read: &mut [u8],
    ) -> Result<(), Error> {
        <I2c0 as I2c>::write_read(self, address, write, read)
    }

    async fn transaction(
        &mut self,
        address: u8,
        operations: &mut [Operation<'_>],
    ) -> Result<(), Error> {
        <I2c0 as I2c>::transaction(self, address, operations)
    }
}
