#[doc = "Register `T0HI` reader"]
pub type R = crate::R<T0hiSpec>;
#[doc = "Field `HI` reader - t0_hi"]
pub type HiR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:21 - t0_hi"]
    #[inline(always)]
    pub fn hi(&self) -> HiR {
        HiR::new(self.bits & 0x003f_ffff)
    }
}
#[doc = "TIMG_T0HI_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`t0hi::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct T0hiSpec;
impl crate::RegisterSpec for T0hiSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`t0hi::R`](R) reader structure"]
impl crate::Readable for T0hiSpec {}
#[doc = "`reset()` method sets T0HI to value 0"]
impl crate::Resettable for T0hiSpec {}
