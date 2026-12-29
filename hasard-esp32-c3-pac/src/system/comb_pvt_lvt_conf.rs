#[doc = "Register `COMB_PVT_LVT_CONF` reader"]
pub type R = crate::R<CombPvtLvtConfSpec>;
#[doc = "Register `COMB_PVT_LVT_CONF` writer"]
pub type W = crate::W<CombPvtLvtConfSpec>;
#[doc = "Field `COMB_PATH_LEN_LVT` reader - reg_comb_path_len_lvt"]
pub type CombPathLenLvtR = crate::FieldReader;
#[doc = "Field `COMB_PATH_LEN_LVT` writer - reg_comb_path_len_lvt"]
pub type CombPathLenLvtW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Field `COMB_ERR_CNT_CLR_LVT` writer - reg_comb_err_cnt_clr_lvt"]
pub type CombErrCntClrLvtW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `COMB_PVT_MONITOR_EN_LVT` reader - reg_comb_pvt_monitor_en_lvt"]
pub type CombPvtMonitorEnLvtR = crate::BitReader;
#[doc = "Field `COMB_PVT_MONITOR_EN_LVT` writer - reg_comb_pvt_monitor_en_lvt"]
pub type CombPvtMonitorEnLvtW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:4 - reg_comb_path_len_lvt"]
    #[inline(always)]
    pub fn comb_path_len_lvt(&self) -> CombPathLenLvtR {
        CombPathLenLvtR::new((self.bits & 0x1f) as u8)
    }
    #[doc = "Bit 6 - reg_comb_pvt_monitor_en_lvt"]
    #[inline(always)]
    pub fn comb_pvt_monitor_en_lvt(&self) -> CombPvtMonitorEnLvtR {
        CombPvtMonitorEnLvtR::new(((self.bits >> 6) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:4 - reg_comb_path_len_lvt"]
    #[inline(always)]
    pub fn comb_path_len_lvt(&mut self) -> CombPathLenLvtW<'_, CombPvtLvtConfSpec> {
        CombPathLenLvtW::new(self, 0)
    }
    #[doc = "Bit 5 - reg_comb_err_cnt_clr_lvt"]
    #[inline(always)]
    pub fn comb_err_cnt_clr_lvt(&mut self) -> CombErrCntClrLvtW<'_, CombPvtLvtConfSpec> {
        CombErrCntClrLvtW::new(self, 5)
    }
    #[doc = "Bit 6 - reg_comb_pvt_monitor_en_lvt"]
    #[inline(always)]
    pub fn comb_pvt_monitor_en_lvt(&mut self) -> CombPvtMonitorEnLvtW<'_, CombPvtLvtConfSpec> {
        CombPvtMonitorEnLvtW::new(self, 6)
    }
}
#[doc = "mem pvt register\n\nYou can [`read`](crate::Reg::read) this register and get [`comb_pvt_lvt_conf::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`comb_pvt_lvt_conf::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CombPvtLvtConfSpec;
impl crate::RegisterSpec for CombPvtLvtConfSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`comb_pvt_lvt_conf::R`](R) reader structure"]
impl crate::Readable for CombPvtLvtConfSpec {}
#[doc = "`write(|w| ..)` method takes [`comb_pvt_lvt_conf::W`](W) writer structure"]
impl crate::Writable for CombPvtLvtConfSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets COMB_PVT_LVT_CONF to value 0x03"]
impl crate::Resettable for CombPvtLvtConfSpec {
    const RESET_VALUE: u32 = 0x03;
}
