#[doc = "Register `flash_delay` reader"]
pub type R = crate::R<FlashDelaySpec>;
#[doc = "Register `flash_delay` writer"]
pub type W = crate::W<FlashDelaySpec>;
#[doc = "Field `flash_delay_cycle` reader - "]
pub type FlashDelayCycleR = crate::FieldReader<u16>;
#[doc = "Field `flash_delay_cycle` writer - "]
pub type FlashDelayCycleW<'a, REG> = crate::FieldWriter<'a, REG, 12, u16>;
impl R {
    #[doc = "Bits 0:11"]
    #[inline(always)]
    pub fn flash_delay_cycle(&self) -> FlashDelayCycleR {
        FlashDelayCycleR::new((self.bits & 0x0fff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:11"]
    #[inline(always)]
    pub fn flash_delay_cycle(&mut self) -> FlashDelayCycleW<'_, FlashDelaySpec> {
        FlashDelayCycleW::new(self, 0)
    }
}
#[doc = "flash_delay register\n\nYou can [`read`](crate::Reg::read) this register and get [`flash_delay::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`flash_delay::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct FlashDelaySpec;
impl crate::RegisterSpec for FlashDelaySpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`flash_delay::R`](R) reader structure"]
impl crate::Readable for FlashDelaySpec {}
#[doc = "`write(|w| ..)` method takes [`flash_delay::W`](W) writer structure"]
impl crate::Writable for FlashDelaySpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets flash_delay to value 0"]
impl crate::Resettable for FlashDelaySpec {}
