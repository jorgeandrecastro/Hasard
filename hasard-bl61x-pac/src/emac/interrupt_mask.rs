#[doc = "Register `interrupt_mask` reader"]
pub type R = crate::R<InterruptMaskSpec>;
#[doc = "Register `interrupt_mask` writer"]
pub type W = crate::W<InterruptMaskSpec>;
#[doc = "Field `buffer_transmitted` reader - Buffer transmitted interrupt mask"]
pub use ControlReceiveR as BufferTransmittedR;
#[doc = "Field `transmit_error` reader - Transmit error interrupt mask"]
pub use ControlReceiveR as TransmitErrorR;
#[doc = "Field `frame_received` reader - Frame received interrupt mask"]
pub use ControlReceiveR as FrameReceivedR;
#[doc = "Field `receive_error` reader - Receive error interrupt mask"]
pub use ControlReceiveR as ReceiveErrorR;
#[doc = "Field `busy` reader - Lack of buffer interrupt mask"]
pub use ControlReceiveR as BusyR;
#[doc = "Field `control_transmit` reader - Control frame transmitted interrupt mask"]
pub use ControlReceiveR as ControlTransmitR;
#[doc = "Field `buffer_transmitted` writer - Buffer transmitted interrupt mask"]
pub use ControlReceiveW as BufferTransmittedW;
#[doc = "Field `transmit_error` writer - Transmit error interrupt mask"]
pub use ControlReceiveW as TransmitErrorW;
#[doc = "Field `frame_received` writer - Frame received interrupt mask"]
pub use ControlReceiveW as FrameReceivedW;
#[doc = "Field `receive_error` writer - Receive error interrupt mask"]
pub use ControlReceiveW as ReceiveErrorW;
#[doc = "Field `busy` writer - Lack of buffer interrupt mask"]
pub use ControlReceiveW as BusyW;
#[doc = "Field `control_transmit` writer - Control frame transmitted interrupt mask"]
pub use ControlReceiveW as ControlTransmitW;
#[doc = "Control frame received interrupt mask\n\nValue on reset: 0"]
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
#[doc = "Field `control_receive` reader - Control frame received interrupt mask"]
pub type ControlReceiveR = crate::BitReader<InterruptMask>;
impl ControlReceiveR {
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
#[doc = "Field `control_receive` writer - Control frame received interrupt mask"]
pub type ControlReceiveW<'a, REG> = crate::BitWriter<'a, REG, InterruptMask>;
impl<'a, REG> ControlReceiveW<'a, REG>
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
    #[doc = "Bit 0 - Buffer transmitted interrupt mask"]
    #[inline(always)]
    pub fn buffer_transmitted(&self) -> BufferTransmittedR {
        BufferTransmittedR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Transmit error interrupt mask"]
    #[inline(always)]
    pub fn transmit_error(&self) -> TransmitErrorR {
        TransmitErrorR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Frame received interrupt mask"]
    #[inline(always)]
    pub fn frame_received(&self) -> FrameReceivedR {
        FrameReceivedR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Receive error interrupt mask"]
    #[inline(always)]
    pub fn receive_error(&self) -> ReceiveErrorR {
        ReceiveErrorR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Lack of buffer interrupt mask"]
    #[inline(always)]
    pub fn busy(&self) -> BusyR {
        BusyR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Control frame transmitted interrupt mask"]
    #[inline(always)]
    pub fn control_transmit(&self) -> ControlTransmitR {
        ControlTransmitR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Control frame received interrupt mask"]
    #[inline(always)]
    pub fn control_receive(&self) -> ControlReceiveR {
        ControlReceiveR::new(((self.bits >> 6) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Buffer transmitted interrupt mask"]
    #[inline(always)]
    pub fn buffer_transmitted(&mut self) -> BufferTransmittedW<'_, InterruptMaskSpec> {
        BufferTransmittedW::new(self, 0)
    }
    #[doc = "Bit 1 - Transmit error interrupt mask"]
    #[inline(always)]
    pub fn transmit_error(&mut self) -> TransmitErrorW<'_, InterruptMaskSpec> {
        TransmitErrorW::new(self, 1)
    }
    #[doc = "Bit 2 - Frame received interrupt mask"]
    #[inline(always)]
    pub fn frame_received(&mut self) -> FrameReceivedW<'_, InterruptMaskSpec> {
        FrameReceivedW::new(self, 2)
    }
    #[doc = "Bit 3 - Receive error interrupt mask"]
    #[inline(always)]
    pub fn receive_error(&mut self) -> ReceiveErrorW<'_, InterruptMaskSpec> {
        ReceiveErrorW::new(self, 3)
    }
    #[doc = "Bit 4 - Lack of buffer interrupt mask"]
    #[inline(always)]
    pub fn busy(&mut self) -> BusyW<'_, InterruptMaskSpec> {
        BusyW::new(self, 4)
    }
    #[doc = "Bit 5 - Control frame transmitted interrupt mask"]
    #[inline(always)]
    pub fn control_transmit(&mut self) -> ControlTransmitW<'_, InterruptMaskSpec> {
        ControlTransmitW::new(self, 5)
    }
    #[doc = "Bit 6 - Control frame received interrupt mask"]
    #[inline(always)]
    pub fn control_receive(&mut self) -> ControlReceiveW<'_, InterruptMaskSpec> {
        ControlReceiveW::new(self, 6)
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
#[doc = "`reset()` method sets interrupt_mask to value 0"]
impl crate::Resettable for InterruptMaskSpec {}
