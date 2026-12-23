#[doc = "Register `fpctl` reader"]
pub type R = crate::R<FpctlSpec>;
#[doc = "Register `fpctl` writer"]
pub type W = crate::W<FpctlSpec>;
#[doc = "Field `fp` reader - < EFUSE flash protection value"]
pub type FpR = crate::FieldReader;
#[doc = "Field `fp` writer - < EFUSE flash protection value"]
pub type FpW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
impl R {
    #[doc = "Bits 0:2 - < EFUSE flash protection value"]
    #[inline(always)]
    pub fn fp(&self) -> FpR {
        FpR::new((self.bits & 7) as u8)
    }
}
impl W {
    #[doc = "Bits 0:2 - < EFUSE flash protection value"]
    #[inline(always)]
    pub fn fp(&mut self) -> FpW<'_, FpctlSpec> {
        FpW::new(self, 0)
    }
}
#[doc = "< EFUSE flash protection control register\n\nYou can [`read`](crate::Reg::read) this register and get [`fpctl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`fpctl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct FpctlSpec;
impl crate::RegisterSpec for FpctlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`fpctl::R`](R) reader structure"]
impl crate::Readable for FpctlSpec {}
#[doc = "`write(|w| ..)` method takes [`fpctl::W`](W) writer structure"]
impl crate::Writable for FpctlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets fpctl to value 0"]
impl crate::Resettable for FpctlSpec {}
