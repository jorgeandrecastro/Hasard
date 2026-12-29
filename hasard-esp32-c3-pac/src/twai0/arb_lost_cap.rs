#[doc = "Register `ARB_LOST_CAP` reader"]
pub type R = crate::R<ArbLostCapSpec>;
#[doc = "Field `ARB_LOST_CAP` reader - This register contains information about the bit position of lost arbitration."]
pub type ArbLostCapR = crate::FieldReader;
impl R {
    #[doc = "Bits 0:4 - This register contains information about the bit position of lost arbitration."]
    #[inline(always)]
    pub fn arb_lost_cap(&self) -> ArbLostCapR {
        ArbLostCapR::new((self.bits & 0x1f) as u8)
    }
}
#[doc = "Arbitration Lost Capture Register\n\nYou can [`read`](crate::Reg::read) this register and get [`arb_lost_cap::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ArbLostCapSpec;
impl crate::RegisterSpec for ArbLostCapSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`arb_lost_cap::R`](R) reader structure"]
impl crate::Readable for ArbLostCapSpec {}
#[doc = "`reset()` method sets ARB_LOST_CAP to value 0"]
impl crate::Resettable for ArbLostCapSpec {}
