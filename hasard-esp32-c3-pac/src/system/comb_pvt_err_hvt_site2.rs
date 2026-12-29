#[doc = "Register `COMB_PVT_ERR_HVT_SITE2` reader"]
pub type R = crate::R<CombPvtErrHvtSite2Spec>;
#[doc = "Field `COMB_TIMING_ERR_CNT_HVT_SITE2` reader - reg_comb_timing_err_cnt_hvt_site2"]
pub type CombTimingErrCntHvtSite2R = crate::FieldReader<u16>;
impl R {
    #[doc = "Bits 0:15 - reg_comb_timing_err_cnt_hvt_site2"]
    #[inline(always)]
    pub fn comb_timing_err_cnt_hvt_site2(&self) -> CombTimingErrCntHvtSite2R {
        CombTimingErrCntHvtSite2R::new((self.bits & 0xffff) as u16)
    }
}
#[doc = "mem pvt register\n\nYou can [`read`](crate::Reg::read) this register and get [`comb_pvt_err_hvt_site2::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CombPvtErrHvtSite2Spec;
impl crate::RegisterSpec for CombPvtErrHvtSite2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`comb_pvt_err_hvt_site2::R`](R) reader structure"]
impl crate::Readable for CombPvtErrHvtSite2Spec {}
#[doc = "`reset()` method sets COMB_PVT_ERR_HVT_SITE2 to value 0"]
impl crate::Resettable for CombPvtErrHvtSite2Spec {}
