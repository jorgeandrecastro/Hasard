#[doc = "Register `RND_DATA` reader"]
pub type R = crate::R<RndDataSpec>;
#[doc = "Field `RND_DATA` reader - reg_rnd_data"]
pub type RndDataR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - reg_rnd_data"]
    #[inline(always)]
    pub fn rnd_data(&self) -> RndDataR {
        RndDataR::new(self.bits)
    }
}
#[doc = "APB_CTRL_RND_DATA_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`rnd_data::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RndDataSpec;
impl crate::RegisterSpec for RndDataSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rnd_data::R`](R) reader structure"]
impl crate::Readable for RndDataSpec {}
#[doc = "`reset()` method sets RND_DATA to value 0"]
impl crate::Resettable for RndDataSpec {}
