#[doc = "Register `COMB_PVT_HVT_CONF` reader"]
pub type R = crate::R<CombPvtHvtConfSpec>;
#[doc = "Register `COMB_PVT_HVT_CONF` writer"]
pub type W = crate::W<CombPvtHvtConfSpec>;
#[doc = "Field `COMB_PATH_LEN_HVT` reader - reg_comb_path_len_hvt"]
pub type CombPathLenHvtR = crate::FieldReader;
#[doc = "Field `COMB_PATH_LEN_HVT` writer - reg_comb_path_len_hvt"]
pub type CombPathLenHvtW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Field `COMB_ERR_CNT_CLR_HVT` writer - reg_comb_err_cnt_clr_hvt"]
pub type CombErrCntClrHvtW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `COMB_PVT_MONITOR_EN_HVT` reader - reg_comb_pvt_monitor_en_hvt"]
pub type CombPvtMonitorEnHvtR = crate::BitReader;
#[doc = "Field `COMB_PVT_MONITOR_EN_HVT` writer - reg_comb_pvt_monitor_en_hvt"]
pub type CombPvtMonitorEnHvtW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:4 - reg_comb_path_len_hvt"]
    #[inline(always)]
    pub fn comb_path_len_hvt(&self) -> CombPathLenHvtR {
        CombPathLenHvtR::new((self.bits & 0x1f) as u8)
    }
    #[doc = "Bit 6 - reg_comb_pvt_monitor_en_hvt"]
    #[inline(always)]
    pub fn comb_pvt_monitor_en_hvt(&self) -> CombPvtMonitorEnHvtR {
        CombPvtMonitorEnHvtR::new(((self.bits >> 6) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:4 - reg_comb_path_len_hvt"]
    #[inline(always)]
    pub fn comb_path_len_hvt(&mut self) -> CombPathLenHvtW<'_, CombPvtHvtConfSpec> {
        CombPathLenHvtW::new(self, 0)
    }
    #[doc = "Bit 5 - reg_comb_err_cnt_clr_hvt"]
    #[inline(always)]
    pub fn comb_err_cnt_clr_hvt(&mut self) -> CombErrCntClrHvtW<'_, CombPvtHvtConfSpec> {
        CombErrCntClrHvtW::new(self, 5)
    }
    #[doc = "Bit 6 - reg_comb_pvt_monitor_en_hvt"]
    #[inline(always)]
    pub fn comb_pvt_monitor_en_hvt(&mut self) -> CombPvtMonitorEnHvtW<'_, CombPvtHvtConfSpec> {
        CombPvtMonitorEnHvtW::new(self, 6)
    }
}
#[doc = "mem pvt register\n\nYou can [`read`](crate::Reg::read) this register and get [`comb_pvt_hvt_conf::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`comb_pvt_hvt_conf::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CombPvtHvtConfSpec;
impl crate::RegisterSpec for CombPvtHvtConfSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`comb_pvt_hvt_conf::R`](R) reader structure"]
impl crate::Readable for CombPvtHvtConfSpec {}
#[doc = "`write(|w| ..)` method takes [`comb_pvt_hvt_conf::W`](W) writer structure"]
impl crate::Writable for CombPvtHvtConfSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets COMB_PVT_HVT_CONF to value 0x03"]
impl crate::Resettable for CombPvtHvtConfSpec {
    const RESET_VALUE: u32 = 0x03;
}
