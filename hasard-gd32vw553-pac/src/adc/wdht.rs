#[doc = "Register `wdht` reader"]
pub type R = crate::R<WdhtSpec>;
#[doc = "Register `wdht` writer"]
pub type W = crate::W<WdhtSpec>;
#[doc = "Field `wdht` reader - < analog watchdog high threshold"]
pub type WdhtR = crate::FieldReader<u16>;
#[doc = "Field `wdht` writer - < analog watchdog high threshold"]
pub type WdhtW<'a, REG> = crate::FieldWriter<'a, REG, 12, u16>;
impl R {
    #[doc = "Bits 0:11 - < analog watchdog high threshold"]
    #[inline(always)]
    pub fn wdht(&self) -> WdhtR {
        WdhtR::new((self.bits & 0x0fff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:11 - < analog watchdog high threshold"]
    #[inline(always)]
    pub fn wdht(&mut self) -> WdhtW<'_, WdhtSpec> {
        WdhtW::new(self, 0)
    }
}
#[doc = "< ADC watchdog high threshold register\n\nYou can [`read`](crate::Reg::read) this register and get [`wdht::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wdht::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct WdhtSpec;
impl crate::RegisterSpec for WdhtSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`wdht::R`](R) reader structure"]
impl crate::Readable for WdhtSpec {}
#[doc = "`write(|w| ..)` method takes [`wdht::W`](W) writer structure"]
impl crate::Writable for WdhtSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets wdht to value 0"]
impl crate::Resettable for WdhtSpec {}
