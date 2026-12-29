#[doc = "Register `COMB_PVT_ERR_LVT_SITE0` reader"]
pub type R = crate::R<CombPvtErrLvtSite0Spec>;
#[doc = "Field `COMB_TIMING_ERR_CNT_LVT_SITE0` reader - reg_comb_timing_err_cnt_lvt_site0"]
pub type CombTimingErrCntLvtSite0R = crate::FieldReader<u16>;
impl R {
    #[doc = "Bits 0:15 - reg_comb_timing_err_cnt_lvt_site0"]
    #[inline(always)]
    pub fn comb_timing_err_cnt_lvt_site0(&self) -> CombTimingErrCntLvtSite0R {
        CombTimingErrCntLvtSite0R::new((self.bits & 0xffff) as u16)
    }
}
#[doc = "mem pvt register\n\nYou can [`read`](crate::Reg::read) this register and get [`comb_pvt_err_lvt_site0::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CombPvtErrLvtSite0Spec;
impl crate::RegisterSpec for CombPvtErrLvtSite0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`comb_pvt_err_lvt_site0::R`](R) reader structure"]
impl crate::Readable for CombPvtErrLvtSite0Spec {}
#[doc = "`reset()` method sets COMB_PVT_ERR_LVT_SITE0 to value 0"]
impl crate::Resettable for CombPvtErrLvtSite0Spec {}
