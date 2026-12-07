#[doc = "Register `interrupt_mask` reader"]
pub type R = crate::R<InterruptMaskSpec>;
#[doc = "Register `interrupt_mask` writer"]
pub type W = crate::W<InterruptMaskSpec>;
#[doc = "Field `transmit_transfer` reader - Transmit transfer finish signal interrupt mask"]
pub use AutoBaudrateFiveFiveR as TransmitTransferR;
#[doc = "Field `receive_transfer` reader - Receive transfer finish signal interrupt mask"]
pub use AutoBaudrateFiveFiveR as ReceiveTransferR;
#[doc = "Field `transmit_fifo_ready` reader - Transmit FIFO ready signal interrupt mask"]
pub use AutoBaudrateFiveFiveR as TransmitFifoReadyR;
#[doc = "Field `receive_fifo_ready` reader - Receive FIFO ready signal interrupt mask"]
pub use AutoBaudrateFiveFiveR as ReceiveFifoReadyR;
#[doc = "Field `receive_timeout` reader - Receive timed-out interrupt mask"]
pub use AutoBaudrateFiveFiveR as ReceiveTimeoutR;
#[doc = "Field `receive_parity` reader - Receive parity check failure interrupt mask"]
pub use AutoBaudrateFiveFiveR as ReceiveParityR;
#[doc = "Field `transmit_fifo_error` reader - Transmit FIFO overflow or underflow interrupt mask"]
pub use AutoBaudrateFiveFiveR as TransmitFifoErrorR;
#[doc = "Field `receive_fifo_error` reader - Receive FIFO overflow or underflow interrupt mask"]
pub use AutoBaudrateFiveFiveR as ReceiveFifoErrorR;
#[doc = "Field `receive_sync_error` reader - Receive LIN mode synchronization field error interrupt mask"]
pub use AutoBaudrateFiveFiveR as ReceiveSyncErrorR;
#[doc = "Field `receive_byte_count` reader - Receive byte count reached interrupt mask"]
pub use AutoBaudrateFiveFiveR as ReceiveByteCountR;
#[doc = "Field `auto_baudrate_start_bit` reader - Receive auto baudrate detection finished using start bit interrupt mask"]
pub use AutoBaudrateFiveFiveR as AutoBaudrateStartBitR;
#[doc = "Field `transmit_transfer` writer - Transmit transfer finish signal interrupt mask"]
pub use AutoBaudrateFiveFiveW as TransmitTransferW;
#[doc = "Field `receive_transfer` writer - Receive transfer finish signal interrupt mask"]
pub use AutoBaudrateFiveFiveW as ReceiveTransferW;
#[doc = "Field `transmit_fifo_ready` writer - Transmit FIFO ready signal interrupt mask"]
pub use AutoBaudrateFiveFiveW as TransmitFifoReadyW;
#[doc = "Field `receive_fifo_ready` writer - Receive FIFO ready signal interrupt mask"]
pub use AutoBaudrateFiveFiveW as ReceiveFifoReadyW;
#[doc = "Field `receive_timeout` writer - Receive timed-out interrupt mask"]
pub use AutoBaudrateFiveFiveW as ReceiveTimeoutW;
#[doc = "Field `receive_parity` writer - Receive parity check failure interrupt mask"]
pub use AutoBaudrateFiveFiveW as ReceiveParityW;
#[doc = "Field `transmit_fifo_error` writer - Transmit FIFO overflow or underflow interrupt mask"]
pub use AutoBaudrateFiveFiveW as TransmitFifoErrorW;
#[doc = "Field `receive_fifo_error` writer - Receive FIFO overflow or underflow interrupt mask"]
pub use AutoBaudrateFiveFiveW as ReceiveFifoErrorW;
#[doc = "Field `receive_sync_error` writer - Receive LIN mode synchronization field error interrupt mask"]
pub use AutoBaudrateFiveFiveW as ReceiveSyncErrorW;
#[doc = "Field `receive_byte_count` writer - Receive byte count reached interrupt mask"]
pub use AutoBaudrateFiveFiveW as ReceiveByteCountW;
#[doc = "Field `auto_baudrate_start_bit` writer - Receive auto baudrate detection finished using start bit interrupt mask"]
pub use AutoBaudrateFiveFiveW as AutoBaudrateStartBitW;
#[doc = "Receive auto baudrate detection finished using 0x55 occurred\n\nValue on reset: 1"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InterruptMask {
    #[doc = "1: Mask interrupt"]
    Mask = 1,
    #[doc = "0: Unmask interrupt"]
    Unmask = 0,
}
impl From<InterruptMask> for bool {
    #[inline(always)]
    fn from(variant: InterruptMask) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `auto_baudrate_five_five` reader - Receive auto baudrate detection finished using 0x55 occurred"]
pub type AutoBaudrateFiveFiveR = crate::BitReader<InterruptMask>;
impl AutoBaudrateFiveFiveR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> InterruptMask {
        match self.bits {
            true => InterruptMask::Mask,
            false => InterruptMask::Unmask,
        }
    }
    #[doc = "Mask interrupt"]
    #[inline(always)]
    pub fn is_mask(&self) -> bool {
        *self == InterruptMask::Mask
    }
    #[doc = "Unmask interrupt"]
    #[inline(always)]
    pub fn is_unmask(&self) -> bool {
        *self == InterruptMask::Unmask
    }
}
#[doc = "Field `auto_baudrate_five_five` writer - Receive auto baudrate detection finished using 0x55 occurred"]
pub type AutoBaudrateFiveFiveW<'a, REG> = crate::BitWriter<'a, REG, InterruptMask>;
impl<'a, REG> AutoBaudrateFiveFiveW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Mask interrupt"]
    #[inline(always)]
    pub fn mask(self) -> &'a mut crate::W<REG> {
        self.variant(InterruptMask::Mask)
    }
    #[doc = "Unmask interrupt"]
    #[inline(always)]
    pub fn unmask(self) -> &'a mut crate::W<REG> {
        self.variant(InterruptMask::Unmask)
    }
}
impl R {
    #[doc = "Bit 0 - Transmit transfer finish signal interrupt mask"]
    #[inline(always)]
    pub fn transmit_transfer(&self) -> TransmitTransferR {
        TransmitTransferR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Receive transfer finish signal interrupt mask"]
    #[inline(always)]
    pub fn receive_transfer(&self) -> ReceiveTransferR {
        ReceiveTransferR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Transmit FIFO ready signal interrupt mask"]
    #[inline(always)]
    pub fn transmit_fifo_ready(&self) -> TransmitFifoReadyR {
        TransmitFifoReadyR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Receive FIFO ready signal interrupt mask"]
    #[inline(always)]
    pub fn receive_fifo_ready(&self) -> ReceiveFifoReadyR {
        ReceiveFifoReadyR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Receive timed-out interrupt mask"]
    #[inline(always)]
    pub fn receive_timeout(&self) -> ReceiveTimeoutR {
        ReceiveTimeoutR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Receive parity check failure interrupt mask"]
    #[inline(always)]
    pub fn receive_parity(&self) -> ReceiveParityR {
        ReceiveParityR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Transmit FIFO overflow or underflow interrupt mask"]
    #[inline(always)]
    pub fn transmit_fifo_error(&self) -> TransmitFifoErrorR {
        TransmitFifoErrorR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Receive FIFO overflow or underflow interrupt mask"]
    #[inline(always)]
    pub fn receive_fifo_error(&self) -> ReceiveFifoErrorR {
        ReceiveFifoErrorR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Receive LIN mode synchronization field error interrupt mask"]
    #[inline(always)]
    pub fn receive_sync_error(&self) -> ReceiveSyncErrorR {
        ReceiveSyncErrorR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Receive byte count reached interrupt mask"]
    #[inline(always)]
    pub fn receive_byte_count(&self) -> ReceiveByteCountR {
        ReceiveByteCountR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Receive auto baudrate detection finished using start bit interrupt mask"]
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
impl W {
    #[doc = "Bit 0 - Transmit transfer finish signal interrupt mask"]
    #[inline(always)]
    pub fn transmit_transfer(&mut self) -> TransmitTransferW<'_, InterruptMaskSpec> {
        TransmitTransferW::new(self, 0)
    }
    #[doc = "Bit 1 - Receive transfer finish signal interrupt mask"]
    #[inline(always)]
    pub fn receive_transfer(&mut self) -> ReceiveTransferW<'_, InterruptMaskSpec> {
        ReceiveTransferW::new(self, 1)
    }
    #[doc = "Bit 2 - Transmit FIFO ready signal interrupt mask"]
    #[inline(always)]
    pub fn transmit_fifo_ready(&mut self) -> TransmitFifoReadyW<'_, InterruptMaskSpec> {
        TransmitFifoReadyW::new(self, 2)
    }
    #[doc = "Bit 3 - Receive FIFO ready signal interrupt mask"]
    #[inline(always)]
    pub fn receive_fifo_ready(&mut self) -> ReceiveFifoReadyW<'_, InterruptMaskSpec> {
        ReceiveFifoReadyW::new(self, 3)
    }
    #[doc = "Bit 4 - Receive timed-out interrupt mask"]
    #[inline(always)]
    pub fn receive_timeout(&mut self) -> ReceiveTimeoutW<'_, InterruptMaskSpec> {
        ReceiveTimeoutW::new(self, 4)
    }
    #[doc = "Bit 5 - Receive parity check failure interrupt mask"]
    #[inline(always)]
    pub fn receive_parity(&mut self) -> ReceiveParityW<'_, InterruptMaskSpec> {
        ReceiveParityW::new(self, 5)
    }
    #[doc = "Bit 6 - Transmit FIFO overflow or underflow interrupt mask"]
    #[inline(always)]
    pub fn transmit_fifo_error(&mut self) -> TransmitFifoErrorW<'_, InterruptMaskSpec> {
        TransmitFifoErrorW::new(self, 6)
    }
    #[doc = "Bit 7 - Receive FIFO overflow or underflow interrupt mask"]
    #[inline(always)]
    pub fn receive_fifo_error(&mut self) -> ReceiveFifoErrorW<'_, InterruptMaskSpec> {
        ReceiveFifoErrorW::new(self, 7)
    }
    #[doc = "Bit 8 - Receive LIN mode synchronization field error interrupt mask"]
    #[inline(always)]
    pub fn receive_sync_error(&mut self) -> ReceiveSyncErrorW<'_, InterruptMaskSpec> {
        ReceiveSyncErrorW::new(self, 8)
    }
    #[doc = "Bit 9 - Receive byte count reached interrupt mask"]
    #[inline(always)]
    pub fn receive_byte_count(&mut self) -> ReceiveByteCountW<'_, InterruptMaskSpec> {
        ReceiveByteCountW::new(self, 9)
    }
    #[doc = "Bit 10 - Receive auto baudrate detection finished using start bit interrupt mask"]
    #[inline(always)]
    pub fn auto_baudrate_start_bit(&mut self) -> AutoBaudrateStartBitW<'_, InterruptMaskSpec> {
        AutoBaudrateStartBitW::new(self, 10)
    }
    #[doc = "Bit 11 - Receive auto baudrate detection finished using 0x55 occurred"]
    #[inline(always)]
    pub fn auto_baudrate_five_five(&mut self) -> AutoBaudrateFiveFiveW<'_, InterruptMaskSpec> {
        AutoBaudrateFiveFiveW::new(self, 11)
    }
}
#[doc = "Interrupt mask register\n\nYou can [`read`](crate::Reg::read) this register and get [`interrupt_mask::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`interrupt_mask::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct InterruptMaskSpec;
impl crate::RegisterSpec for InterruptMaskSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`interrupt_mask::R`](R) reader structure"]
impl crate::Readable for InterruptMaskSpec {}
#[doc = "`write(|w| ..)` method takes [`interrupt_mask::W`](W) writer structure"]
impl crate::Writable for InterruptMaskSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets interrupt_mask to value 0x0fff"]
impl crate::Resettable for InterruptMaskSpec {
    const RESET_VALUE: u32 = 0x0fff;
}
