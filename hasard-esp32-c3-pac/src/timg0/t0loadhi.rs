#[doc = "Register `T0LOADHI` reader"]
pub type R = crate::R<T0loadhiSpec>;
#[doc = "Register `T0LOADHI` writer"]
pub type W = crate::W<T0loadhiSpec>;
#[doc = "Field `LOAD_HI` reader - reg_t0_load_hi."]
pub type LoadHiR = crate::FieldReader<u32>;
#[doc = "Field `LOAD_HI` writer - reg_t0_load_hi."]
pub type LoadHiW<'a, REG> = crate::FieldWriter<'a, REG, 22, u32>;
impl R {
    #[doc = "Bits 0:21 - reg_t0_load_hi."]
    #[inline(always)]
    pub fn load_hi(&self) -> LoadHiR {
        LoadHiR::new(self.bits & 0x003f_ffff)
    }
}
impl W {
    #[doc = "Bits 0:21 - reg_t0_load_hi."]
    #[inline(always)]
    pub fn load_hi(&mut self) -> LoadHiW<'_, T0loadhiSpec> {
        LoadHiW::new(self, 0)
    }
}
#[doc = "TIMG_T0LOADHI_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`t0loadhi::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`t0loadhi::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct T0loadhiSpec;
impl crate::RegisterSpec for T0loadhiSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`t0loadhi::R`](R) reader structure"]
impl crate::Readable for T0loadhiSpec {}
#[doc = "`write(|w| ..)` method takes [`t0loadhi::W`](W) writer structure"]
impl crate::Writable for T0loadhiSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets T0LOADHI to value 0"]
impl crate::Resettable for T0loadhiSpec {}
