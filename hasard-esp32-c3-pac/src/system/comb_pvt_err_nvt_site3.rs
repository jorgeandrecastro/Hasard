#[doc = "Register `COMB_PVT_ERR_NVT_SITE3` reader"]
pub type R = crate::R<CombPvtErrNvtSite3Spec>;
#[doc = "Field `COMB_TIMING_ERR_CNT_NVT_SITE3` reader - reg_comb_timing_err_cnt_nvt_site3"]
pub type CombTimingErrCntNvtSite3R = crate::FieldReader<u16>;
impl R {
    #[doc = "Bits 0:15 - reg_comb_timing_err_cnt_nvt_site3"]
    #[inline(always)]
    pub fn comb_timing_err_cnt_nvt_site3(&self) -> CombTimingErrCntNvtSite3R {
        CombTimingErrCntNvtSite3R::new((self.bits & 0xffff) as u16)
    }
}
#[doc = "mem pvt register\n\nYou can [`read`](crate::Reg::read) this register and get [`comb_pvt_err_nvt_site3::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CombPvtErrNvtSite3Spec;
impl crate::RegisterSpec for CombPvtErrNvtSite3Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`comb_pvt_err_nvt_site3::R`](R) reader structure"]
impl crate::Readable for CombPvtErrNvtSite3Spec {}
#[doc = "`reset()` method sets COMB_PVT_ERR_NVT_SITE3 to value 0"]
impl crate::Resettable for CombPvtErrNvtSite3Spec {}
