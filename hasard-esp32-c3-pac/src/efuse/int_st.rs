#[doc = "Register `INT_ST` reader"]
pub type R = crate::R<IntStSpec>;
#[doc = "Field `READ_DONE_INT_ST` reader - The status signal for read_done interrupt."]
pub type ReadDoneIntStR = crate::BitReader;
#[doc = "Field `PGM_DONE_INT_ST` reader - The status signal for pgm_done interrupt."]
pub type PgmDoneIntStR = crate::BitReader;
impl R {
    #[doc = "Bit 0 - The status signal for read_done interrupt."]
    #[inline(always)]
    pub fn read_done_int_st(&self) -> ReadDoneIntStR {
        ReadDoneIntStR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - The status signal for pgm_done interrupt."]
    #[inline(always)]
    pub fn pgm_done_int_st(&self) -> PgmDoneIntStR {
        PgmDoneIntStR::new(((self.bits >> 1) & 1) != 0)
    }
}
#[doc = "eFuse interrupt status register.\n\nYou can [`read`](crate::Reg::read) this register and get [`int_st::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IntStSpec;
impl crate::RegisterSpec for IntStSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`int_st::R`](R) reader structure"]
impl crate::Readable for IntStSpec {}
#[doc = "`reset()` method sets INT_ST to value 0"]
impl crate::Resettable for IntStSpec {}
