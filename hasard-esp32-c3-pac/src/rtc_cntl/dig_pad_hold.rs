#[doc = "Register `DIG_PAD_HOLD` reader"]
pub type R = crate::R<DigPadHoldSpec>;
#[doc = "Register `DIG_PAD_HOLD` writer"]
pub type W = crate::W<DigPadHoldSpec>;
#[doc = "Field `DIG_PAD_HOLD` reader - the configure of digital pad"]
pub type DigPadHoldR = crate::FieldReader<u32>;
#[doc = "Field `DIG_PAD_HOLD` writer - the configure of digital pad"]
pub type DigPadHoldW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - the configure of digital pad"]
    #[inline(always)]
    pub fn dig_pad_hold(&self) -> DigPadHoldR {
        DigPadHoldR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - the configure of digital pad"]
    #[inline(always)]
    pub fn dig_pad_hold(&mut self) -> DigPadHoldW<'_, DigPadHoldSpec> {
        DigPadHoldW::new(self, 0)
    }
}
#[doc = "rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`dig_pad_hold::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dig_pad_hold::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DigPadHoldSpec;
impl crate::RegisterSpec for DigPadHoldSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dig_pad_hold::R`](R) reader structure"]
impl crate::Readable for DigPadHoldSpec {}
#[doc = "`write(|w| ..)` method takes [`dig_pad_hold::W`](W) writer structure"]
impl crate::Writable for DigPadHoldSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DIG_PAD_HOLD to value 0"]
impl crate::Resettable for DigPadHoldSpec {}
