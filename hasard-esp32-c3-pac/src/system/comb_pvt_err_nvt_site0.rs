#[doc = "Register `COMB_PVT_ERR_NVT_SITE0` reader"]
pub type R = crate::R<CombPvtErrNvtSite0Spec>;
#[doc = "Field `COMB_TIMING_ERR_CNT_NVT_SITE0` reader - reg_comb_timing_err_cnt_nvt_site0"]
pub type CombTimingErrCntNvtSite0R = crate::FieldReader<u16>;
impl R {
    #[doc = "Bits 0:15 - reg_comb_timing_err_cnt_nvt_site0"]
    #[inline(always)]
    pub fn comb_timing_err_cnt_nvt_site0(&self) -> CombTimingErrCntNvtSite0R {
        CombTimingErrCntNvtSite0R::new((self.bits & 0xffff) as u16)
    }
}
#[doc = "mem pvt register\n\nYou can [`read`](crate::Reg::read) this register and get [`comb_pvt_err_nvt_site0::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CombPvtErrNvtSite0Spec;
impl crate::RegisterSpec for CombPvtErrNvtSite0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`comb_pvt_err_nvt_site0::R`](R) reader structure"]
impl crate::Readable for CombPvtErrNvtSite0Spec {}
#[doc = "`reset()` method sets COMB_PVT_ERR_NVT_SITE0 to value 0"]
impl crate::Resettable for CombPvtErrNvtSite0Spec {}
