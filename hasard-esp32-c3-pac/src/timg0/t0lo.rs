#[doc = "Register `T0LO` reader"]
pub type R = crate::R<T0loSpec>;
#[doc = "Field `LO` reader - t0_lo"]
pub type LoR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - t0_lo"]
    #[inline(always)]
    pub fn lo(&self) -> LoR {
        LoR::new(self.bits)
    }
}
#[doc = "TIMG_T0LO_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`t0lo::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct T0loSpec;
impl crate::RegisterSpec for T0loSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`t0lo::R`](R) reader structure"]
impl crate::Readable for T0loSpec {}
#[doc = "`reset()` method sets T0LO to value 0"]
impl crate::Resettable for T0loSpec {}
