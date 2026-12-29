#[doc = "Register `COMB_PVT_ERR_HVT_SITE1` reader"]
pub type R = crate::R<CombPvtErrHvtSite1Spec>;
#[doc = "Field `COMB_TIMING_ERR_CNT_HVT_SITE1` reader - reg_comb_timing_err_cnt_hvt_site1"]
pub type CombTimingErrCntHvtSite1R = crate::FieldReader<u16>;
impl R {
    #[doc = "Bits 0:15 - reg_comb_timing_err_cnt_hvt_site1"]
    #[inline(always)]
    pub fn comb_timing_err_cnt_hvt_site1(&self) -> CombTimingErrCntHvtSite1R {
        CombTimingErrCntHvtSite1R::new((self.bits & 0xffff) as u16)
    }
}
#[doc = "mem pvt register\n\nYou can [`read`](crate::Reg::read) this register and get [`comb_pvt_err_hvt_site1::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CombPvtErrHvtSite1Spec;
impl crate::RegisterSpec for CombPvtErrHvtSite1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`comb_pvt_err_hvt_site1::R`](R) reader structure"]
impl crate::Readable for CombPvtErrHvtSite1Spec {}
#[doc = "`reset()` method sets COMB_PVT_ERR_HVT_SITE1 to value 0"]
impl crate::Resettable for CombPvtErrHvtSite1Spec {}
