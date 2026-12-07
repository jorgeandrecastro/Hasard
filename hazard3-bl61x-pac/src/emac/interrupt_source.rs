#[doc = "Register `interrupt_source` reader"]
pub type R = crate::R<InterruptSourceSpec>;
#[doc = "Register `interrupt_source` writer"]
pub type W = crate::W<InterruptSourceSpec>;
#[doc = "Field `buffer_transmitted` reader - Buffer transmitted interrupt state"]
pub use ControlReceiveR as BufferTransmittedR;
#[doc = "Field `transmit_error` reader - Transmit error interrupt state"]
pub use ControlReceiveR as TransmitErrorR;
#[doc = "Field `frame_received` reader - Frame received interrupt state"]
pub use ControlReceiveR as FrameReceivedR;
#[doc = "Field `receive_error` reader - Receive error interrupt state"]
pub use ControlReceiveR as ReceiveErrorR;
#[doc = "Field `busy` reader - Lack of buffer interrupt state"]
pub use ControlReceiveR as BusyR;
#[doc = "Field `control_transmit` reader - Control frame transmitted interrupt state"]
pub use ControlReceiveR as ControlTransmitR;
#[doc = "Field `buffer_transmitted` writer - Buffer transmitted interrupt state"]
pub use ControlReceiveW as BufferTransmittedW;
#[doc = "Field `transmit_error` writer - Transmit error interrupt state"]
pub use ControlReceiveW as TransmitErrorW;
#[doc = "Field `frame_received` writer - Frame received interrupt state"]
pub use ControlReceiveW as FrameReceivedW;
#[doc = "Field `receive_error` writer - Receive error interrupt state"]
pub use ControlReceiveW as ReceiveErrorW;
#[doc = "Field `busy` writer - Lack of buffer interrupt state"]
pub use ControlReceiveW as BusyW;
#[doc = "Field `control_transmit` writer - Control frame transmitted interrupt state"]
pub use ControlReceiveW as ControlTransmitW;
#[doc = "Control frame received interrupt state\n\nValue on reset: 0"]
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
#[doc = "Field `control_receive` reader - Control frame received interrupt state"]
pub type ControlReceiveR = crate::BitReader<InterruptState>;
impl ControlReceiveR {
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
#[doc = "Field `control_receive` writer - Control frame received interrupt state"]
pub type ControlReceiveW<'a, REG> = crate::BitWriter1C<'a, REG, InterruptState>;
impl<'a, REG> ControlReceiveW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Has interrupt"]
    #[inline(always)]
    pub fn has_interrupt(self) -> &'a mut crate::W<REG> {
        self.variant(InterruptState::HasInterrupt)
    }
    #[doc = "No interrupt occurred"]
    #[inline(always)]
    pub fn no_interrupt(self) -> &'a mut crate::W<REG> {
        self.variant(InterruptState::NoInterrupt)
    }
}
impl R {
    #[doc = "Bit 0 - Buffer transmitted interrupt state"]
    #[inline(always)]
    pub fn buffer_transmitted(&self) -> BufferTransmittedR {
        BufferTransmittedR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Transmit error interrupt state"]
    #[inline(always)]
    pub fn transmit_error(&self) -> TransmitErrorR {
        TransmitErrorR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Frame received interrupt state"]
    #[inline(always)]
    pub fn frame_received(&self) -> FrameReceivedR {
        FrameReceivedR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Receive error interrupt state"]
    #[inline(always)]
    pub fn receive_error(&self) -> ReceiveErrorR {
        ReceiveErrorR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Lack of buffer interrupt state"]
    #[inline(always)]
    pub fn busy(&self) -> BusyR {
        BusyR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Control frame transmitted interrupt state"]
    #[inline(always)]
    pub fn control_transmit(&self) -> ControlTransmitR {
        ControlTransmitR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Control frame received interrupt state"]
    #[inline(always)]
    pub fn control_receive(&self) -> ControlReceiveR {
        ControlReceiveR::new(((self.bits >> 6) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Buffer transmitted interrupt state"]
    #[inline(always)]
    pub fn buffer_transmitted(&mut self) -> BufferTransmittedW<'_, InterruptSourceSpec> {
        BufferTransmittedW::new(self, 0)
    }
    #[doc = "Bit 1 - Transmit error interrupt state"]
    #[inline(always)]
    pub fn transmit_error(&mut self) -> TransmitErrorW<'_, InterruptSourceSpec> {
        TransmitErrorW::new(self, 1)
    }
    #[doc = "Bit 2 - Frame received interrupt state"]
    #[inline(always)]
    pub fn frame_received(&mut self) -> FrameReceivedW<'_, InterruptSourceSpec> {
        FrameReceivedW::new(self, 2)
    }
    #[doc = "Bit 3 - Receive error interrupt state"]
    #[inline(always)]
    pub fn receive_error(&mut self) -> ReceiveErrorW<'_, InterruptSourceSpec> {
        ReceiveErrorW::new(self, 3)
    }
    #[doc = "Bit 4 - Lack of buffer interrupt state"]
    #[inline(always)]
    pub fn busy(&mut self) -> BusyW<'_, InterruptSourceSpec> {
        BusyW::new(self, 4)
    }
    #[doc = "Bit 5 - Control frame transmitted interrupt state"]
    #[inline(always)]
    pub fn control_transmit(&mut self) -> ControlTransmitW<'_, InterruptSourceSpec> {
        ControlTransmitW::new(self, 5)
    }
    #[doc = "Bit 6 - Control frame received interrupt state"]
    #[inline(always)]
    pub fn control_receive(&mut self) -> ControlReceiveW<'_, InterruptSourceSpec> {
        ControlReceiveW::new(self, 6)
    }
}
#[doc = "Interrupt source register\n\nYou can [`read`](crate::Reg::read) this register and get [`interrupt_source::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`interrupt_source::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct InterruptSourceSpec;
impl crate::RegisterSpec for InterruptSourceSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`interrupt_source::R`](R) reader structure"]
impl crate::Readable for InterruptSourceSpec {}
#[doc = "`write(|w| ..)` method takes [`interrupt_source::W`](W) writer structure"]
impl crate::Writable for InterruptSourceSpec {
    type Safety = crate::Unsafe;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0x7f;
}
#[doc = "`reset()` method sets interrupt_source to value 0"]
impl crate::Resettable for InterruptSourceSpec {}
