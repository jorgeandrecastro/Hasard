#[doc = "Register `interrupt_enable` reader"]
pub type R = crate::R<InterruptEnableSpec>;
#[doc = "Register `interrupt_enable` writer"]
pub type W = crate::W<InterruptEnableSpec>;
#[doc = "Field `transmit_transfer` reader - Transmit transfer signal interrupt enable"]
pub use AutoBaudrateFiveFiveR as TransmitTransferR;
#[doc = "Field `receive_transfer` reader - Receive transfer signal interrupt enable"]
pub use AutoBaudrateFiveFiveR as ReceiveTransferR;
#[doc = "Field `transmit_fifo_ready` reader - Transmit FIFO ready signal interrupt enable"]
pub use AutoBaudrateFiveFiveR as TransmitFifoReadyR;
#[doc = "Field `receive_fifo_ready` reader - Receive FIFO ready signal interrupt enable"]
pub use AutoBaudrateFiveFiveR as ReceiveFifoReadyR;
#[doc = "Field `receive_timeout` reader - Receive timed-out interrupt enable"]
pub use AutoBaudrateFiveFiveR as ReceiveTimeoutR;
#[doc = "Field `receive_parity` reader - Receive parity check failure interrupt enable"]
pub use AutoBaudrateFiveFiveR as ReceiveParityR;
#[doc = "Field `transmit_fifo_error` reader - Transmit FIFO overflow or underflow interrupt enable"]
pub use AutoBaudrateFiveFiveR as TransmitFifoErrorR;
#[doc = "Field `receive_fifo_error` reader - Receive FIFO overflow or underflow interrupt enable"]
pub use AutoBaudrateFiveFiveR as ReceiveFifoErrorR;
#[doc = "Field `receive_sync_error` reader - Receive LIN mode synchronization field error interrupt enable"]
pub use AutoBaudrateFiveFiveR as ReceiveSyncErrorR;
#[doc = "Field `receive_byte_count` reader - Receive byte count reached interrupt enable"]
pub use AutoBaudrateFiveFiveR as ReceiveByteCountR;
#[doc = "Field `auto_baudrate_start_bit` reader - Receive auto baudrate detection finished using start bit interrupt enable"]
pub use AutoBaudrateFiveFiveR as AutoBaudrateStartBitR;
#[doc = "Field `transmit_transfer` writer - Transmit transfer signal interrupt enable"]
pub use AutoBaudrateFiveFiveW as TransmitTransferW;
#[doc = "Field `receive_transfer` writer - Receive transfer signal interrupt enable"]
pub use AutoBaudrateFiveFiveW as ReceiveTransferW;
#[doc = "Field `transmit_fifo_ready` writer - Transmit FIFO ready signal interrupt enable"]
pub use AutoBaudrateFiveFiveW as TransmitFifoReadyW;
#[doc = "Field `receive_fifo_ready` writer - Receive FIFO ready signal interrupt enable"]
pub use AutoBaudrateFiveFiveW as ReceiveFifoReadyW;
#[doc = "Field `receive_timeout` writer - Receive timed-out interrupt enable"]
pub use AutoBaudrateFiveFiveW as ReceiveTimeoutW;
#[doc = "Field `receive_parity` writer - Receive parity check failure interrupt enable"]
pub use AutoBaudrateFiveFiveW as ReceiveParityW;
#[doc = "Field `transmit_fifo_error` writer - Transmit FIFO overflow or underflow interrupt enable"]
pub use AutoBaudrateFiveFiveW as TransmitFifoErrorW;
#[doc = "Field `receive_fifo_error` writer - Receive FIFO overflow or underflow interrupt enable"]
pub use AutoBaudrateFiveFiveW as ReceiveFifoErrorW;
#[doc = "Field `receive_sync_error` writer - Receive LIN mode synchronization field error interrupt enable"]
pub use AutoBaudrateFiveFiveW as ReceiveSyncErrorW;
#[doc = "Field `receive_byte_count` writer - Receive byte count reached interrupt enable"]
pub use AutoBaudrateFiveFiveW as ReceiveByteCountW;
#[doc = "Field `auto_baudrate_start_bit` writer - Receive auto baudrate detection finished using start bit interrupt enable"]
pub use AutoBaudrateFiveFiveW as AutoBaudrateStartBitW;
#[doc = "Receive auto baudrate detection finished using 0x55 interrupt enable\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InterruptEnable {
    #[doc = "1: Enable interrupt"]
    Enable = 1,
    #[doc = "0: Disable interrupt"]
    Disable = 0,
}
impl From<InterruptEnable> for bool {
    #[inline(always)]
    fn from(variant: InterruptEnable) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `auto_baudrate_five_five` reader - Receive auto baudrate detection finished using 0x55 interrupt enable"]
pub type AutoBaudrateFiveFiveR = crate::BitReader<InterruptEnable>;
impl AutoBaudrateFiveFiveR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> InterruptEnable {
        match self.bits {
            true => InterruptEnable::Enable,
            false => InterruptEnable::Disable,
        }
    }
    #[doc = "Enable interrupt"]
    #[inline(always)]
    pub fn is_enable(&self) -> bool {
        *self == InterruptEnable::Enable
    }
    #[doc = "Disable interrupt"]
    #[inline(always)]
    pub fn is_disable(&self) -> bool {
        *self == InterruptEnable::Disable
    }
}
#[doc = "Field `auto_baudrate_five_five` writer - Receive auto baudrate detection finished using 0x55 interrupt enable"]
pub type AutoBaudrateFiveFiveW<'a, REG> = crate::BitWriter<'a, REG, InterruptEnable>;
impl<'a, REG> AutoBaudrateFiveFiveW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable interrupt"]
    #[inline(always)]
    pub fn enable(self) -> &'a mut crate::W<REG> {
        self.variant(InterruptEnable::Enable)
    }
    #[doc = "Disable interrupt"]
    #[inline(always)]
    pub fn disable(self) -> &'a mut crate::W<REG> {
        self.variant(InterruptEnable::Disable)
    }
}
impl R {
    #[doc = "Bit 0 - Transmit transfer signal interrupt enable"]
    #[inline(always)]
    pub fn transmit_transfer(&self) -> TransmitTransferR {
        TransmitTransferR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Receive transfer signal interrupt enable"]
    #[inline(always)]
    pub fn receive_transfer(&self) -> ReceiveTransferR {
        ReceiveTransferR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Transmit FIFO ready signal interrupt enable"]
    #[inline(always)]
    pub fn transmit_fifo_ready(&self) -> TransmitFifoReadyR {
        TransmitFifoReadyR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Receive FIFO ready signal interrupt enable"]
    #[inline(always)]
    pub fn receive_fifo_ready(&self) -> ReceiveFifoReadyR {
        ReceiveFifoReadyR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Receive timed-out interrupt enable"]
    #[inline(always)]
    pub fn receive_timeout(&self) -> ReceiveTimeoutR {
        ReceiveTimeoutR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Receive parity check failure interrupt enable"]
    #[inline(always)]
    pub fn receive_parity(&self) -> ReceiveParityR {
        ReceiveParityR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Transmit FIFO overflow or underflow interrupt enable"]
    #[inline(always)]
    pub fn transmit_fifo_error(&self) -> TransmitFifoErrorR {
        TransmitFifoErrorR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Receive FIFO overflow or underflow interrupt enable"]
    #[inline(always)]
    pub fn receive_fifo_error(&self) -> ReceiveFifoErrorR {
        ReceiveFifoErrorR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Receive LIN mode synchronization field error interrupt enable"]
    #[inline(always)]
    pub fn receive_sync_error(&self) -> ReceiveSyncErrorR {
        ReceiveSyncErrorR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Receive byte count reached interrupt enable"]
    #[inline(always)]
    pub fn receive_byte_count(&self) -> ReceiveByteCountR {
        ReceiveByteCountR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Receive auto baudrate detection finished using start bit interrupt enable"]
    #[inline(always)]
    pub fn auto_baudrate_start_bit(&self) -> AutoBaudrateStartBitR {
        AutoBaudrateStartBitR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Receive auto baudrate detection finished using 0x55 interrupt enable"]
    #[inline(always)]
    pub fn auto_baudrate_five_five(&self) -> AutoBaudrateFiveFiveR {
        AutoBaudrateFiveFiveR::new(((self.bits >> 11) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Transmit transfer signal interrupt enable"]
    #[inline(always)]
    pub fn transmit_transfer(&mut self) -> TransmitTransferW<'_, InterruptEnableSpec> {
        TransmitTransferW::new(self, 0)
    }
    #[doc = "Bit 1 - Receive transfer signal interrupt enable"]
    #[inline(always)]
    pub fn receive_transfer(&mut self) -> ReceiveTransferW<'_, InterruptEnableSpec> {
        ReceiveTransferW::new(self, 1)
    }
    #[doc = "Bit 2 - Transmit FIFO ready signal interrupt enable"]
    #[inline(always)]
    pub fn transmit_fifo_ready(&mut self) -> TransmitFifoReadyW<'_, InterruptEnableSpec> {
        TransmitFifoReadyW::new(self, 2)
    }
    #[doc = "Bit 3 - Receive FIFO ready signal interrupt enable"]
    #[inline(always)]
    pub fn receive_fifo_ready(&mut self) -> ReceiveFifoReadyW<'_, InterruptEnableSpec> {
        ReceiveFifoReadyW::new(self, 3)
    }
    #[doc = "Bit 4 - Receive timed-out interrupt enable"]
    #[inline(always)]
    pub fn receive_timeout(&mut self) -> ReceiveTimeoutW<'_, InterruptEnableSpec> {
        ReceiveTimeoutW::new(self, 4)
    }
    #[doc = "Bit 5 - Receive parity check failure interrupt enable"]
    #[inline(always)]
    pub fn receive_parity(&mut self) -> ReceiveParityW<'_, InterruptEnableSpec> {
        ReceiveParityW::new(self, 5)
    }
    #[doc = "Bit 6 - Transmit FIFO overflow or underflow interrupt enable"]
    #[inline(always)]
    pub fn transmit_fifo_error(&mut self) -> TransmitFifoErrorW<'_, InterruptEnableSpec> {
        TransmitFifoErrorW::new(self, 6)
    }
    #[doc = "Bit 7 - Receive FIFO overflow or underflow interrupt enable"]
    #[inline(always)]
    pub fn receive_fifo_error(&mut self) -> ReceiveFifoErrorW<'_, InterruptEnableSpec> {
        ReceiveFifoErrorW::new(self, 7)
    }
    #[doc = "Bit 8 - Receive LIN mode synchronization field error interrupt enable"]
    #[inline(always)]
    pub fn receive_sync_error(&mut self) -> ReceiveSyncErrorW<'_, InterruptEnableSpec> {
        ReceiveSyncErrorW::new(self, 8)
    }
    #[doc = "Bit 9 - Receive byte count reached interrupt enable"]
    #[inline(always)]
    pub fn receive_byte_count(&mut self) -> ReceiveByteCountW<'_, InterruptEnableSpec> {
        ReceiveByteCountW::new(self, 9)
    }
    #[doc = "Bit 10 - Receive auto baudrate detection finished using start bit interrupt enable"]
    #[inline(always)]
    pub fn auto_baudrate_start_bit(&mut self) -> AutoBaudrateStartBitW<'_, InterruptEnableSpec> {
        AutoBaudrateStartBitW::new(self, 10)
    }
    #[doc = "Bit 11 - Receive auto baudrate detection finished using 0x55 interrupt enable"]
    #[inline(always)]
    pub fn auto_baudrate_five_five(&mut self) -> AutoBaudrateFiveFiveW<'_, InterruptEnableSpec> {
        AutoBaudrateFiveFiveW::new(self, 11)
    }
}
#[doc = "Interrupt enable register\n\nYou can [`read`](crate::Reg::read) this register and get [`interrupt_enable::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`interrupt_enable::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct InterruptEnableSpec;
impl crate::RegisterSpec for InterruptEnableSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`interrupt_enable::R`](R) reader structure"]
impl crate::Readable for InterruptEnableSpec {}
#[doc = "`write(|w| ..)` method takes [`interrupt_enable::W`](W) writer structure"]
impl crate::Writable for InterruptEnableSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets interrupt_enable to value 0xff"]
impl crate::Resettable for InterruptEnableSpec {
    const RESET_VALUE: u32 = 0xff;
}
