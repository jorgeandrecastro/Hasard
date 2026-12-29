#[doc = "Register `INT_CLR` writer"]
pub type W = crate::W<IntClrSpec>;
#[doc = "Field `LSTIMER0_OVF_INT_CLR` writer - reg_lstimer0_ovf_int_clr."]
pub type Lstimer0OvfIntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `LSTIMER1_OVF_INT_CLR` writer - reg_lstimer1_ovf_int_clr."]
pub type Lstimer1OvfIntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `LSTIMER2_OVF_INT_CLR` writer - reg_lstimer2_ovf_int_clr."]
pub type Lstimer2OvfIntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `LSTIMER3_OVF_INT_CLR` writer - reg_lstimer3_ovf_int_clr."]
pub type Lstimer3OvfIntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `DUTY_CHNG_END_LSCH0_INT_CLR` writer - reg_duty_chng_end_lsch0_int_clr."]
pub type DutyChngEndLsch0IntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `DUTY_CHNG_END_LSCH1_INT_CLR` writer - reg_duty_chng_end_lsch1_int_clr."]
pub type DutyChngEndLsch1IntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `DUTY_CHNG_END_LSCH2_INT_CLR` writer - reg_duty_chng_end_lsch2_int_clr."]
pub type DutyChngEndLsch2IntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `DUTY_CHNG_END_LSCH3_INT_CLR` writer - reg_duty_chng_end_lsch3_int_clr."]
pub type DutyChngEndLsch3IntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `DUTY_CHNG_END_LSCH4_INT_CLR` writer - reg_duty_chng_end_lsch4_int_clr."]
pub type DutyChngEndLsch4IntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `DUTY_CHNG_END_LSCH5_INT_CLR` writer - reg_duty_chng_end_lsch5_int_clr."]
pub type DutyChngEndLsch5IntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `OVF_CNT_LSCH0_INT_CLR` writer - reg_ovf_cnt_lsch0_int_clr."]
pub type OvfCntLsch0IntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `OVF_CNT_LSCH1_INT_CLR` writer - reg_ovf_cnt_lsch1_int_clr."]
pub type OvfCntLsch1IntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `OVF_CNT_LSCH2_INT_CLR` writer - reg_ovf_cnt_lsch2_int_clr."]
pub type OvfCntLsch2IntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `OVF_CNT_LSCH3_INT_CLR` writer - reg_ovf_cnt_lsch3_int_clr."]
pub type OvfCntLsch3IntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `OVF_CNT_LSCH4_INT_CLR` writer - reg_ovf_cnt_lsch4_int_clr."]
pub type OvfCntLsch4IntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `OVF_CNT_LSCH5_INT_CLR` writer - reg_ovf_cnt_lsch5_int_clr."]
pub type OvfCntLsch5IntClrW<'a, REG> = crate::BitWriter<'a, REG>;
impl W {
    #[doc = "Bit 0 - reg_lstimer0_ovf_int_clr."]
    #[inline(always)]
    pub fn lstimer0_ovf_int_clr(&mut self) -> Lstimer0OvfIntClrW<'_, IntClrSpec> {
        Lstimer0OvfIntClrW::new(self, 0)
    }
    #[doc = "Bit 1 - reg_lstimer1_ovf_int_clr."]
    #[inline(always)]
    pub fn lstimer1_ovf_int_clr(&mut self) -> Lstimer1OvfIntClrW<'_, IntClrSpec> {
        Lstimer1OvfIntClrW::new(self, 1)
    }
    #[doc = "Bit 2 - reg_lstimer2_ovf_int_clr."]
    #[inline(always)]
    pub fn lstimer2_ovf_int_clr(&mut self) -> Lstimer2OvfIntClrW<'_, IntClrSpec> {
        Lstimer2OvfIntClrW::new(self, 2)
    }
    #[doc = "Bit 3 - reg_lstimer3_ovf_int_clr."]
    #[inline(always)]
    pub fn lstimer3_ovf_int_clr(&mut self) -> Lstimer3OvfIntClrW<'_, IntClrSpec> {
        Lstimer3OvfIntClrW::new(self, 3)
    }
    #[doc = "Bit 4 - reg_duty_chng_end_lsch0_int_clr."]
    #[inline(always)]
    pub fn duty_chng_end_lsch0_int_clr(&mut self) -> DutyChngEndLsch0IntClrW<'_, IntClrSpec> {
        DutyChngEndLsch0IntClrW::new(self, 4)
    }
    #[doc = "Bit 5 - reg_duty_chng_end_lsch1_int_clr."]
    #[inline(always)]
    pub fn duty_chng_end_lsch1_int_clr(&mut self) -> DutyChngEndLsch1IntClrW<'_, IntClrSpec> {
        DutyChngEndLsch1IntClrW::new(self, 5)
    }
    #[doc = "Bit 6 - reg_duty_chng_end_lsch2_int_clr."]
    #[inline(always)]
    pub fn duty_chng_end_lsch2_int_clr(&mut self) -> DutyChngEndLsch2IntClrW<'_, IntClrSpec> {
        DutyChngEndLsch2IntClrW::new(self, 6)
    }
    #[doc = "Bit 7 - reg_duty_chng_end_lsch3_int_clr."]
    #[inline(always)]
    pub fn duty_chng_end_lsch3_int_clr(&mut self) -> DutyChngEndLsch3IntClrW<'_, IntClrSpec> {
        DutyChngEndLsch3IntClrW::new(self, 7)
    }
    #[doc = "Bit 8 - reg_duty_chng_end_lsch4_int_clr."]
    #[inline(always)]
    pub fn duty_chng_end_lsch4_int_clr(&mut self) -> DutyChngEndLsch4IntClrW<'_, IntClrSpec> {
        DutyChngEndLsch4IntClrW::new(self, 8)
    }
    #[doc = "Bit 9 - reg_duty_chng_end_lsch5_int_clr."]
    #[inline(always)]
    pub fn duty_chng_end_lsch5_int_clr(&mut self) -> DutyChngEndLsch5IntClrW<'_, IntClrSpec> {
        DutyChngEndLsch5IntClrW::new(self, 9)
    }
    #[doc = "Bit 10 - reg_ovf_cnt_lsch0_int_clr."]
    #[inline(always)]
    pub fn ovf_cnt_lsch0_int_clr(&mut self) -> OvfCntLsch0IntClrW<'_, IntClrSpec> {
        OvfCntLsch0IntClrW::new(self, 10)
    }
    #[doc = "Bit 11 - reg_ovf_cnt_lsch1_int_clr."]
    #[inline(always)]
    pub fn ovf_cnt_lsch1_int_clr(&mut self) -> OvfCntLsch1IntClrW<'_, IntClrSpec> {
        OvfCntLsch1IntClrW::new(self, 11)
    }
    #[doc = "Bit 12 - reg_ovf_cnt_lsch2_int_clr."]
    #[inline(always)]
    pub fn ovf_cnt_lsch2_int_clr(&mut self) -> OvfCntLsch2IntClrW<'_, IntClrSpec> {
        OvfCntLsch2IntClrW::new(self, 12)
    }
    #[doc = "Bit 13 - reg_ovf_cnt_lsch3_int_clr."]
    #[inline(always)]
    pub fn ovf_cnt_lsch3_int_clr(&mut self) -> OvfCntLsch3IntClrW<'_, IntClrSpec> {
        OvfCntLsch3IntClrW::new(self, 13)
    }
    #[doc = "Bit 14 - reg_ovf_cnt_lsch4_int_clr."]
    #[inline(always)]
    pub fn ovf_cnt_lsch4_int_clr(&mut self) -> OvfCntLsch4IntClrW<'_, IntClrSpec> {
        OvfCntLsch4IntClrW::new(self, 14)
    }
    #[doc = "Bit 15 - reg_ovf_cnt_lsch5_int_clr."]
    #[inline(always)]
    pub fn ovf_cnt_lsch5_int_clr(&mut self) -> OvfCntLsch5IntClrW<'_, IntClrSpec> {
        OvfCntLsch5IntClrW::new(self, 15)
    }
}
#[doc = "LEDC_INT_CLR.\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`int_clr::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IntClrSpec;
impl crate::RegisterSpec for IntClrSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`int_clr::W`](W) writer structure"]
impl crate::Writable for IntClrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets INT_CLR to value 0"]
impl crate::Resettable for IntClrSpec {}
