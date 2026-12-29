#[doc = "Register `INT_ST` reader"]
pub type R = crate::R<IntStSpec>;
#[doc = "Field `TARGET0_INT_ST` reader - reg_target0_int_st"]
pub type Target0IntStR = crate::BitReader;
#[doc = "Field `TARGET1_INT_ST` reader - reg_target1_int_st"]
pub type Target1IntStR = crate::BitReader;
#[doc = "Field `TARGET2_INT_ST` reader - reg_target2_int_st"]
pub type Target2IntStR = crate::BitReader;
impl R {
    #[doc = "Bit 0 - reg_target0_int_st"]
    #[inline(always)]
    pub fn target0_int_st(&self) -> Target0IntStR {
        Target0IntStR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - reg_target1_int_st"]
    #[inline(always)]
    pub fn target1_int_st(&self) -> Target1IntStR {
        Target1IntStR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - reg_target2_int_st"]
    #[inline(always)]
    pub fn target2_int_st(&self) -> Target2IntStR {
        Target2IntStR::new(((self.bits >> 2) & 1) != 0)
    }
}
#[doc = "SYSTIMER_INT_ST.\n\nYou can [`read`](crate::Reg::read) this register and get [`int_st::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IntStSpec;
impl crate::RegisterSpec for IntStSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`int_st::R`](R) reader structure"]
impl crate::Readable for IntStSpec {}
#[doc = "`reset()` method sets INT_ST to value 0"]
impl crate::Resettable for IntStSpec {}
