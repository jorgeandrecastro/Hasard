#[doc = "Register `interrupt_state` reader"]
pub type R = crate::R<InterruptStateSpec>;
#[doc = "Field `transmit_transfer` reader - Transmit transfer finish signal raised"]
pub use AutoBaudrateFiveFiveR as TransmitTransferR;
#[doc = "Field `receive_transfer` reader - Receive transfer finish signal raised"]
pub use AutoBaudrateFiveFiveR as ReceiveTransferR;
#[doc = "Field `transmit_fifo_ready` reader - Transmit FIFO ready signal raised"]
pub use AutoBaudrateFiveFiveR as TransmitFifoReadyR;
#[doc = "Field `receive_fifo_ready` reader - Receive FIFO ready signal raised"]
pub use AutoBaudrateFiveFiveR as ReceiveFifoReadyR;
#[doc = "Field `receive_timeout` reader - Receive timed-out interrupt occurred"]
pub use AutoBaudrateFiveFiveR as ReceiveTimeoutR;
#[doc = "Field `receive_parity` reader - Receive parity check failure occurred"]
pub use AutoBaudrateFiveFiveR as ReceiveParityR;
#[doc = "Field `transmit_fifo_error` reader - Transmit FIFO overflow or underflow occurred"]
pub use AutoBaudrateFiveFiveR as TransmitFifoErrorR;
#[doc = "Field `receive_fifo_error` reader - Receive FIFO overflow or underflow occurred"]
pub use AutoBaudrateFiveFiveR as ReceiveFifoErrorR;
#[doc = "Field `receive_sync_error` reader - Receive LIN mode synchronization field error occurred"]
pub use AutoBaudrateFiveFiveR as ReceiveSyncErrorR;
#[doc = "Field `receive_byte_count` reader - Receive byte count reached occurred"]
pub use AutoBaudrateFiveFiveR as ReceiveByteCountR;
#[doc = "Field `auto_baudrate_start_bit` reader - Receive auto baudrate detection finished using start bit occurred"]
pub use AutoBaudrateFiveFiveR as AutoBaudrateStartBitR;
#[doc = "Receive auto baudrate detection finished using 0x55 occurred\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InterruptState {
    #[doc = "1: Has interrupt"]
    HasInterrupt = 1,
    #[doc = "0: No interrupt occurred"]
    NoInterrupt = 0,
}
impl From<InterruptState> for bool {
    #[inline(always)]
    fn from(variant: InterruptState) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `auto_baudrate_five_five` reader - Receive auto baudrate detection finished using 0x55 occurred"]
pub type AutoBaudrateFiveFiveR = crate::BitReader<InterruptState>;
impl AutoBaudrateFiveFiveR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> InterruptState {
        match self.bits {
            true => InterruptState::HasInterrupt,
            false => InterruptState::NoInterrupt,
        }
    }
    #[doc = "Has interrupt"]
    #[inline(always)]
    pub fn is_has_interrupt(&self) -> bool {
        *self == InterruptState::HasInterrupt
    }
    #[doc = "No interrupt occurred"]
    #[inline(always)]
    pub fn is_no_interrupt(&self) -> bool {
        *self == InterruptState::NoInterrupt
    }
}
impl R {
    #[doc = "Bit 0 - Transmit transfer finish signal raised"]
    #[inline(always)]
    pub fn transmit_transfer(&self) -> TransmitTransferR {
        TransmitTransferR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Receive transfer finish signal raised"]
    #[inline(always)]
    pub fn receive_transfer(&self) -> ReceiveTransferR {
        ReceiveTransferR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Transmit FIFO ready signal raised"]
    #[inline(always)]
    pub fn transmit_fifo_ready(&self) -> TransmitFifoReadyR {
        TransmitFifoReadyR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Receive FIFO ready signal raised"]
    #[inline(always)]
    pub fn receive_fifo_ready(&self) -> ReceiveFifoReadyR {
        ReceiveFifoReadyR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Receive timed-out interrupt occurred"]
    #[inline(always)]
    pub fn receive_timeout(&self) -> ReceiveTimeoutR {
        ReceiveTimeoutR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Receive parity check failure occurred"]
    #[inline(always)]
    pub fn receive_parity(&self) -> ReceiveParityR {
        ReceiveParityR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Transmit FIFO overflow or underflow occurred"]
    #[inline(always)]
    pub fn transmit_fifo_error(&self) -> TransmitFifoErrorR {
        TransmitFifoErrorR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Receive FIFO overflow or underflow occurred"]
    #[inline(always)]
    pub fn receive_fifo_error(&self) -> ReceiveFifoErrorR {
        ReceiveFifoErrorR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Receive LIN mode synchronization field error occurred"]
    #[inline(always)]
    pub fn receive_sync_error(&self) -> ReceiveSyncErrorR {
        ReceiveSyncErrorR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Receive byte count reached occurred"]
    #[inline(always)]
    pub fn receive_byte_count(&self) -> ReceiveByteCountR {
        ReceiveByteCountR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Receive auto baudrate detection finished using start bit occurred"]
    #[inline(always)]
    pub fn auto_baudrate_start_bit(&self) -> AutoBaudrateStartBitR {
        AutoBaudrateStartBitR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Receive auto baudrate detection finished using 0x55 occurred"]
    #[inline(always)]
    pub fn auto_baudrate_five_five(&self) -> AutoBaudrateFiveFiveR {
        AutoBaudrateFiveFiveR::new(((self.bits >> 11) & 1) != 0)
    }
}
#[doc = "Interrupt state register\n\nYou can [`read`](crate::Reg::read) this register and get [`interrupt_state::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct InterruptStateSpec;
impl crate::RegisterSpec for InterruptStateSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`interrupt_state::R`](R) reader structure"]
impl crate::Readable for InterruptStateSpec {}
#[doc = "`reset()` method sets interrupt_state to value 0x04"]
impl crate::Resettable for InterruptStateSpec {
    const RESET_VALUE: u32 = 0x04;
}
