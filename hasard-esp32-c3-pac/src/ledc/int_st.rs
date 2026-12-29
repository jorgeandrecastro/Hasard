#[doc = "Register `INT_ST` reader"]
pub type R = crate::R<IntStSpec>;
#[doc = "Field `LSTIMER0_OVF_INT_ST` reader - reg_lstimer0_ovf_int_st."]
pub type Lstimer0OvfIntStR = crate::BitReader;
#[doc = "Field `LSTIMER1_OVF_INT_ST` reader - reg_lstimer1_ovf_int_st."]
pub type Lstimer1OvfIntStR = crate::BitReader;
#[doc = "Field `LSTIMER2_OVF_INT_ST` reader - reg_lstimer2_ovf_int_st."]
pub type Lstimer2OvfIntStR = crate::BitReader;
#[doc = "Field `LSTIMER3_OVF_INT_ST` reader - reg_lstimer3_ovf_int_st."]
pub type Lstimer3OvfIntStR = crate::BitReader;
#[doc = "Field `DUTY_CHNG_END_LSCH0_INT_ST` reader - reg_duty_chng_end_lsch0_int_st."]
pub type DutyChngEndLsch0IntStR = crate::BitReader;
#[doc = "Field `DUTY_CHNG_END_LSCH1_INT_ST` reader - reg_duty_chng_end_lsch1_int_st."]
pub type DutyChngEndLsch1IntStR = crate::BitReader;
#[doc = "Field `DUTY_CHNG_END_LSCH2_INT_ST` reader - reg_duty_chng_end_lsch2_int_st."]
pub type DutyChngEndLsch2IntStR = crate::BitReader;
#[doc = "Field `DUTY_CHNG_END_LSCH3_INT_ST` reader - reg_duty_chng_end_lsch3_int_st."]
pub type DutyChngEndLsch3IntStR = crate::BitReader;
#[doc = "Field `DUTY_CHNG_END_LSCH4_INT_ST` reader - reg_duty_chng_end_lsch4_int_st."]
pub type DutyChngEndLsch4IntStR = crate::BitReader;
#[doc = "Field `DUTY_CHNG_END_LSCH5_INT_ST` reader - reg_duty_chng_end_lsch5_int_st."]
pub type DutyChngEndLsch5IntStR = crate::BitReader;
#[doc = "Field `OVF_CNT_LSCH0_INT_ST` reader - reg_ovf_cnt_lsch0_int_st."]
pub type OvfCntLsch0IntStR = crate::BitReader;
#[doc = "Field `OVF_CNT_LSCH1_INT_ST` reader - reg_ovf_cnt_lsch1_int_st."]
pub type OvfCntLsch1IntStR = crate::BitReader;
#[doc = "Field `OVF_CNT_LSCH2_INT_ST` reader - reg_ovf_cnt_lsch2_int_st."]
pub type OvfCntLsch2IntStR = crate::BitReader;
#[doc = "Field `OVF_CNT_LSCH3_INT_ST` reader - reg_ovf_cnt_lsch3_int_st."]
pub type OvfCntLsch3IntStR = crate::BitReader;
#[doc = "Field `OVF_CNT_LSCH4_INT_ST` reader - reg_ovf_cnt_lsch4_int_st."]
pub type OvfCntLsch4IntStR = crate::BitReader;
#[doc = "Field `OVF_CNT_LSCH5_INT_ST` reader - reg_ovf_cnt_lsch5_int_st."]
pub type OvfCntLsch5IntStR = crate::BitReader;
impl R {
    #[doc = "Bit 0 - reg_lstimer0_ovf_int_st."]
    #[inline(always)]
    pub fn lstimer0_ovf_int_st(&self) -> Lstimer0OvfIntStR {
        Lstimer0OvfIntStR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - reg_lstimer1_ovf_int_st."]
    #[inline(always)]
    pub fn lstimer1_ovf_int_st(&self) -> Lstimer1OvfIntStR {
        Lstimer1OvfIntStR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - reg_lstimer2_ovf_int_st."]
    #[inline(always)]
    pub fn lstimer2_ovf_int_st(&self) -> Lstimer2OvfIntStR {
        Lstimer2OvfIntStR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - reg_lstimer3_ovf_int_st."]
    #[inline(always)]
    pub fn lstimer3_ovf_int_st(&self) -> Lstimer3OvfIntStR {
        Lstimer3OvfIntStR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - reg_duty_chng_end_lsch0_int_st."]
    #[inline(always)]
    pub fn duty_chng_end_lsch0_int_st(&self) -> DutyChngEndLsch0IntStR {
        DutyChngEndLsch0IntStR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - reg_duty_chng_end_lsch1_int_st."]
    #[inline(always)]
    pub fn duty_chng_end_lsch1_int_st(&self) -> DutyChngEndLsch1IntStR {
        DutyChngEndLsch1IntStR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - reg_duty_chng_end_lsch2_int_st."]
    #[inline(always)]
    pub fn duty_chng_end_lsch2_int_st(&self) -> DutyChngEndLsch2IntStR {
        DutyChngEndLsch2IntStR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - reg_duty_chng_end_lsch3_int_st."]
    #[inline(always)]
    pub fn duty_chng_end_lsch3_int_st(&self) -> DutyChngEndLsch3IntStR {
        DutyChngEndLsch3IntStR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - reg_duty_chng_end_lsch4_int_st."]
    #[inline(always)]
    pub fn duty_chng_end_lsch4_int_st(&self) -> DutyChngEndLsch4IntStR {
        DutyChngEndLsch4IntStR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - reg_duty_chng_end_lsch5_int_st."]
    #[inline(always)]
    pub fn duty_chng_end_lsch5_int_st(&self) -> DutyChngEndLsch5IntStR {
        DutyChngEndLsch5IntStR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - reg_ovf_cnt_lsch0_int_st."]
    #[inline(always)]
    pub fn ovf_cnt_lsch0_int_st(&self) -> OvfCntLsch0IntStR {
        OvfCntLsch0IntStR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - reg_ovf_cnt_lsch1_int_st."]
    #[inline(always)]
    pub fn ovf_cnt_lsch1_int_st(&self) -> OvfCntLsch1IntStR {
        OvfCntLsch1IntStR::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - reg_ovf_cnt_lsch2_int_st."]
    #[inline(always)]
    pub fn ovf_cnt_lsch2_int_st(&self) -> OvfCntLsch2IntStR {
        OvfCntLsch2IntStR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - reg_ovf_cnt_lsch3_int_st."]
    #[inline(always)]
    pub fn ovf_cnt_lsch3_int_st(&self) -> OvfCntLsch3IntStR {
        OvfCntLsch3IntStR::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - reg_ovf_cnt_lsch4_int_st."]
    #[inline(always)]
    pub fn ovf_cnt_lsch4_int_st(&self) -> OvfCntLsch4IntStR {
        OvfCntLsch4IntStR::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - reg_ovf_cnt_lsch5_int_st."]
    #[inline(always)]
    pub fn ovf_cnt_lsch5_int_st(&self) -> OvfCntLsch5IntStR {
        OvfCntLsch5IntStR::new(((self.bits >> 15) & 1) != 0)
    }
}
#[doc = "LEDC_INT_ST.\n\nYou can [`read`](crate::Reg::read) this register and get [`int_st::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IntStSpec;
impl crate::RegisterSpec for IntStSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`int_st::R`](R) reader structure"]
impl crate::Readable for IntStSpec {}
#[doc = "`reset()` method sets INT_ST to value 0"]
impl crate::Resettable for IntStSpec {}
