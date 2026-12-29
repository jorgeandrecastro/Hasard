#[doc = "Register `COMB_PVT_NVT_CONF` reader"]
pub type R = crate::R<CombPvtNvtConfSpec>;
#[doc = "Register `COMB_PVT_NVT_CONF` writer"]
pub type W = crate::W<CombPvtNvtConfSpec>;
#[doc = "Field `COMB_PATH_LEN_NVT` reader - reg_comb_path_len_nvt"]
pub type CombPathLenNvtR = crate::FieldReader;
#[doc = "Field `COMB_PATH_LEN_NVT` writer - reg_comb_path_len_nvt"]
pub type CombPathLenNvtW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Field `COMB_ERR_CNT_CLR_NVT` writer - reg_comb_err_cnt_clr_nvt"]
pub type CombErrCntClrNvtW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `COMB_PVT_MONITOR_EN_NVT` reader - reg_comb_pvt_monitor_en_nvt"]
pub type CombPvtMonitorEnNvtR = crate::BitReader;
#[doc = "Field `COMB_PVT_MONITOR_EN_NVT` writer - reg_comb_pvt_monitor_en_nvt"]
pub type CombPvtMonitorEnNvtW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:4 - reg_comb_path_len_nvt"]
    #[inline(always)]
    pub fn comb_path_len_nvt(&self) -> CombPathLenNvtR {
        CombPathLenNvtR::new((self.bits & 0x1f) as u8)
    }
    #[doc = "Bit 6 - reg_comb_pvt_monitor_en_nvt"]
    #[inline(always)]
    pub fn comb_pvt_monitor_en_nvt(&self) -> CombPvtMonitorEnNvtR {
        CombPvtMonitorEnNvtR::new(((self.bits >> 6) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:4 - reg_comb_path_len_nvt"]
    #[inline(always)]
    pub fn comb_path_len_nvt(&mut self) -> CombPathLenNvtW<'_, CombPvtNvtConfSpec> {
        CombPathLenNvtW::new(self, 0)
    }
    #[doc = "Bit 5 - reg_comb_err_cnt_clr_nvt"]
    #[inline(always)]
    pub fn comb_err_cnt_clr_nvt(&mut self) -> CombErrCntClrNvtW<'_, CombPvtNvtConfSpec> {
        CombErrCntClrNvtW::new(self, 5)
    }
    #[doc = "Bit 6 - reg_comb_pvt_monitor_en_nvt"]
    #[inline(always)]
    pub fn comb_pvt_monitor_en_nvt(&mut self) -> CombPvtMonitorEnNvtW<'_, CombPvtNvtConfSpec> {
        CombPvtMonitorEnNvtW::new(self, 6)
    }
}
#[doc = "mem pvt register\n\nYou can [`read`](crate::Reg::read) this register and get [`comb_pvt_nvt_conf::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`comb_pvt_nvt_conf::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CombPvtNvtConfSpec;
impl crate::RegisterSpec for CombPvtNvtConfSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`comb_pvt_nvt_conf::R`](R) reader structure"]
impl crate::Readable for CombPvtNvtConfSpec {}
#[doc = "`write(|w| ..)` method takes [`comb_pvt_nvt_conf::W`](W) writer structure"]
impl crate::Writable for CombPvtNvtConfSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets COMB_PVT_NVT_CONF to value 0x03"]
impl crate::Resettable for CombPvtNvtConfSpec {
    const RESET_VALUE: u32 = 0x03;
}
