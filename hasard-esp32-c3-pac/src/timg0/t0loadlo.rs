#[doc = "Register `T0LOADLO` reader"]
pub type R = crate::R<T0loadloSpec>;
#[doc = "Register `T0LOADLO` writer"]
pub type W = crate::W<T0loadloSpec>;
#[doc = "Field `LOAD_LO` reader - reg_t0_load_lo."]
pub type LoadLoR = crate::FieldReader<u32>;
#[doc = "Field `LOAD_LO` writer - reg_t0_load_lo."]
pub type LoadLoW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - reg_t0_load_lo."]
    #[inline(always)]
    pub fn load_lo(&self) -> LoadLoR {
        LoadLoR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - reg_t0_load_lo."]
    #[inline(always)]
    pub fn load_lo(&mut self) -> LoadLoW<'_, T0loadloSpec> {
        LoadLoW::new(self, 0)
    }
}
#[doc = "TIMG_T0LOADLO_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`t0loadlo::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`t0loadlo::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct T0loadloSpec;
impl crate::RegisterSpec for T0loadloSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`t0loadlo::R`](R) reader structure"]
impl crate::Readable for T0loadloSpec {}
#[doc = "`write(|w| ..)` method takes [`t0loadlo::W`](W) writer structure"]
impl crate::Writable for T0loadloSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets T0LOADLO to value 0"]
impl crate::Resettable for T0loadloSpec {}
