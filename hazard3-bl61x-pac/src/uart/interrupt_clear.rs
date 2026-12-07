#[doc = "Register `interrupt_clear` writer"]
pub type W = crate::W<InterruptClearSpec>;
#[doc = "Field `transmit_transfer` writer - Write 1 to clear transmit transfer finish signal"]
pub use AutoBaudrateFiveFiveW as TransmitTransferW;
#[doc = "Field `receive_transfer` writer - Write 1 to clear receive transfer finish signal"]
pub use AutoBaudrateFiveFiveW as ReceiveTransferW;
#[doc = "Field `receive_timeout` writer - Write 1 to clear receive timed-out"]
pub use AutoBaudrateFiveFiveW as ReceiveTimeoutW;
#[doc = "Field `receive_parity` writer - Write 1 to clear receive parity check failure"]
pub use AutoBaudrateFiveFiveW as ReceiveParityW;
#[doc = "Field `receive_sync_error` writer - Write 1 to clear receive LIN mode synchronization field error"]
pub use AutoBaudrateFiveFiveW as ReceiveSyncErrorW;
#[doc = "Field `receive_byte_count` writer - Write 1 to clear receive byte count reached"]
pub use AutoBaudrateFiveFiveW as ReceiveByteCountW;
#[doc = "Field `auto_baudrate_start_bit` writer - Write 1 to clear receive auto baudrate detection finished using start bit"]
pub use AutoBaudrateFiveFiveW as AutoBaudrateStartBitW;
#[doc = "Write 1 to clear receive auto baudrate detection finished using 0x55\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InterruptClear {
    #[doc = "1: Write 1 to clear interrupt state"]
    Clear = 1,
}
impl From<InterruptClear> for bool {
    #[inline(always)]
    fn from(variant: InterruptClear) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `auto_baudrate_five_five` writer - Write 1 to clear receive auto baudrate detection finished using 0x55"]
pub type AutoBaudrateFiveFiveW<'a, REG> = crate::BitWriter<'a, REG, InterruptClear>;
impl<'a, REG> AutoBaudrateFiveFiveW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Write 1 to clear interrupt state"]
    #[inline(always)]
    pub fn clear(self) -> &'a mut crate::W<REG> {
        self.variant(InterruptClear::Clear)
    }
}
impl W {
    #[doc = "Bit 0 - Write 1 to clear transmit transfer finish signal"]
    #[inline(always)]
    pub fn transmit_transfer(&mut self) -> TransmitTransferW<'_, InterruptClearSpec> {
        TransmitTransferW::new(self, 0)
    }
    #[doc = "Bit 1 - Write 1 to clear receive transfer finish signal"]
    #[inline(always)]
    pub fn receive_transfer(&mut self) -> ReceiveTransferW<'_, InterruptClearSpec> {
        ReceiveTransferW::new(self, 1)
    }
    #[doc = "Bit 4 - Write 1 to clear receive timed-out"]
    #[inline(always)]
    pub fn receive_timeout(&mut self) -> ReceiveTimeoutW<'_, InterruptClearSpec> {
        ReceiveTimeoutW::new(self, 4)
    }
    #[doc = "Bit 5 - Write 1 to clear receive parity check failure"]
    #[inline(always)]
    pub fn receive_parity(&mut self) -> ReceiveParityW<'_, InterruptClearSpec> {
        ReceiveParityW::new(self, 5)
    }
    #[doc = "Bit 8 - Write 1 to clear receive LIN mode synchronization field error"]
    #[inline(always)]
    pub fn receive_sync_error(&mut self) -> ReceiveSyncErrorW<'_, InterruptClearSpec> {
        ReceiveSyncErrorW::new(self, 8)
    }
    #[doc = "Bit 9 - Write 1 to clear receive byte count reached"]
    #[inline(always)]
    pub fn receive_byte_count(&mut self) -> ReceiveByteCountW<'_, InterruptClearSpec> {
        ReceiveByteCountW::new(self, 9)
    }
    #[doc = "Bit 10 - Write 1 to clear receive auto baudrate detection finished using start bit"]
    #[inline(always)]
    pub fn auto_baudrate_start_bit(&mut self) -> AutoBaudrateStartBitW<'_, InterruptClearSpec> {
        AutoBaudrateStartBitW::new(self, 10)
    }
    #[doc = "Bit 11 - Write 1 to clear receive auto baudrate detection finished using 0x55"]
    #[inline(always)]
    pub fn auto_baudrate_five_five(&mut self) -> AutoBaudrateFiveFiveW<'_, InterruptClearSpec> {
        AutoBaudrateFiveFiveW::new(self, 11)
    }
}
#[doc = "Clear interrupt register\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`interrupt_clear::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct InterruptClearSpec;
impl crate::RegisterSpec for InterruptClearSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`interrupt_clear::W`](W) writer structure"]
impl crate::Writable for InterruptClearSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets interrupt_clear to value 0"]
impl crate::Resettable for InterruptClearSpec {}
