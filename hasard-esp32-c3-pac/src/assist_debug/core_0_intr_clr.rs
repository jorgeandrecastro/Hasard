#[doc = "Register `CORE_0_INTR_CLR` reader"]
pub type R = crate::R<Core0IntrClrSpec>;
#[doc = "Register `CORE_0_INTR_CLR` writer"]
pub type W = crate::W<Core0IntrClrSpec>;
#[doc = "Field `CORE_0_AREA_DRAM0_0_RD_CLR` reader - reg_core_0_area_dram0_0_rd_clr"]
pub type Core0AreaDram0_0RdClrR = crate::BitReader;
#[doc = "Field `CORE_0_AREA_DRAM0_0_RD_CLR` writer - reg_core_0_area_dram0_0_rd_clr"]
pub type Core0AreaDram0_0RdClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CORE_0_AREA_DRAM0_0_WR_CLR` reader - reg_core_0_area_dram0_0_wr_clr"]
pub type Core0AreaDram0_0WrClrR = crate::BitReader;
#[doc = "Field `CORE_0_AREA_DRAM0_0_WR_CLR` writer - reg_core_0_area_dram0_0_wr_clr"]
pub type Core0AreaDram0_0WrClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CORE_0_AREA_DRAM0_1_RD_CLR` reader - reg_core_0_area_dram0_1_rd_clr"]
pub type Core0AreaDram0_1RdClrR = crate::BitReader;
#[doc = "Field `CORE_0_AREA_DRAM0_1_RD_CLR` writer - reg_core_0_area_dram0_1_rd_clr"]
pub type Core0AreaDram0_1RdClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CORE_0_AREA_DRAM0_1_WR_CLR` reader - reg_core_0_area_dram0_1_wr_clr"]
pub type Core0AreaDram0_1WrClrR = crate::BitReader;
#[doc = "Field `CORE_0_AREA_DRAM0_1_WR_CLR` writer - reg_core_0_area_dram0_1_wr_clr"]
pub type Core0AreaDram0_1WrClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CORE_0_AREA_PIF_0_RD_CLR` reader - reg_core_0_area_pif_0_rd_clr"]
pub type Core0AreaPif0RdClrR = crate::BitReader;
#[doc = "Field `CORE_0_AREA_PIF_0_RD_CLR` writer - reg_core_0_area_pif_0_rd_clr"]
pub type Core0AreaPif0RdClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CORE_0_AREA_PIF_0_WR_CLR` reader - reg_core_0_area_pif_0_wr_clr"]
pub type Core0AreaPif0WrClrR = crate::BitReader;
#[doc = "Field `CORE_0_AREA_PIF_0_WR_CLR` writer - reg_core_0_area_pif_0_wr_clr"]
pub type Core0AreaPif0WrClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CORE_0_AREA_PIF_1_RD_CLR` reader - reg_core_0_area_pif_1_rd_clr"]
pub type Core0AreaPif1RdClrR = crate::BitReader;
#[doc = "Field `CORE_0_AREA_PIF_1_RD_CLR` writer - reg_core_0_area_pif_1_rd_clr"]
pub type Core0AreaPif1RdClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CORE_0_AREA_PIF_1_WR_CLR` reader - reg_core_0_area_pif_1_wr_clr"]
pub type Core0AreaPif1WrClrR = crate::BitReader;
#[doc = "Field `CORE_0_AREA_PIF_1_WR_CLR` writer - reg_core_0_area_pif_1_wr_clr"]
pub type Core0AreaPif1WrClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CORE_0_SP_SPILL_MIN_CLR` reader - reg_core_0_sp_spill_min_clr"]
pub type Core0SpSpillMinClrR = crate::BitReader;
#[doc = "Field `CORE_0_SP_SPILL_MIN_CLR` writer - reg_core_0_sp_spill_min_clr"]
pub type Core0SpSpillMinClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CORE_0_SP_SPILL_MAX_CLR` reader - reg_core_0_sp_spill_max_clr"]
pub type Core0SpSpillMaxClrR = crate::BitReader;
#[doc = "Field `CORE_0_SP_SPILL_MAX_CLR` writer - reg_core_0_sp_spill_max_clr"]
pub type Core0SpSpillMaxClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CORE_0_IRAM0_EXCEPTION_MONITOR_CLR` reader - reg_core_0_iram0_exception_monitor_clr"]
pub type Core0Iram0ExceptionMonitorClrR = crate::BitReader;
#[doc = "Field `CORE_0_IRAM0_EXCEPTION_MONITOR_CLR` writer - reg_core_0_iram0_exception_monitor_clr"]
pub type Core0Iram0ExceptionMonitorClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CORE_0_DRAM0_EXCEPTION_MONITOR_CLR` reader - reg_core_0_dram0_exception_monitor_clr"]
pub type Core0Dram0ExceptionMonitorClrR = crate::BitReader;
#[doc = "Field `CORE_0_DRAM0_EXCEPTION_MONITOR_CLR` writer - reg_core_0_dram0_exception_monitor_clr"]
pub type Core0Dram0ExceptionMonitorClrW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - reg_core_0_area_dram0_0_rd_clr"]
    #[inline(always)]
    pub fn core_0_area_dram0_0_rd_clr(&self) -> Core0AreaDram0_0RdClrR {
        Core0AreaDram0_0RdClrR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - reg_core_0_area_dram0_0_wr_clr"]
    #[inline(always)]
    pub fn core_0_area_dram0_0_wr_clr(&self) -> Core0AreaDram0_0WrClrR {
        Core0AreaDram0_0WrClrR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - reg_core_0_area_dram0_1_rd_clr"]
    #[inline(always)]
    pub fn core_0_area_dram0_1_rd_clr(&self) -> Core0AreaDram0_1RdClrR {
        Core0AreaDram0_1RdClrR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - reg_core_0_area_dram0_1_wr_clr"]
    #[inline(always)]
    pub fn core_0_area_dram0_1_wr_clr(&self) -> Core0AreaDram0_1WrClrR {
        Core0AreaDram0_1WrClrR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - reg_core_0_area_pif_0_rd_clr"]
    #[inline(always)]
    pub fn core_0_area_pif_0_rd_clr(&self) -> Core0AreaPif0RdClrR {
        Core0AreaPif0RdClrR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - reg_core_0_area_pif_0_wr_clr"]
    #[inline(always)]
    pub fn core_0_area_pif_0_wr_clr(&self) -> Core0AreaPif0WrClrR {
        Core0AreaPif0WrClrR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - reg_core_0_area_pif_1_rd_clr"]
    #[inline(always)]
    pub fn core_0_area_pif_1_rd_clr(&self) -> Core0AreaPif1RdClrR {
        Core0AreaPif1RdClrR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - reg_core_0_area_pif_1_wr_clr"]
    #[inline(always)]
    pub fn core_0_area_pif_1_wr_clr(&self) -> Core0AreaPif1WrClrR {
        Core0AreaPif1WrClrR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - reg_core_0_sp_spill_min_clr"]
    #[inline(always)]
    pub fn core_0_sp_spill_min_clr(&self) -> Core0SpSpillMinClrR {
        Core0SpSpillMinClrR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - reg_core_0_sp_spill_max_clr"]
    #[inline(always)]
    pub fn core_0_sp_spill_max_clr(&self) -> Core0SpSpillMaxClrR {
        Core0SpSpillMaxClrR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - reg_core_0_iram0_exception_monitor_clr"]
    #[inline(always)]
    pub fn core_0_iram0_exception_monitor_clr(&self) -> Core0Iram0ExceptionMonitorClrR {
        Core0Iram0ExceptionMonitorClrR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - reg_core_0_dram0_exception_monitor_clr"]
    #[inline(always)]
    pub fn core_0_dram0_exception_monitor_clr(&self) -> Core0Dram0ExceptionMonitorClrR {
        Core0Dram0ExceptionMonitorClrR::new(((self.bits >> 11) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - reg_core_0_area_dram0_0_rd_clr"]
    #[inline(always)]
    pub fn core_0_area_dram0_0_rd_clr(&mut self) -> Core0AreaDram0_0RdClrW<'_, Core0IntrClrSpec> {
        Core0AreaDram0_0RdClrW::new(self, 0)
    }
    #[doc = "Bit 1 - reg_core_0_area_dram0_0_wr_clr"]
    #[inline(always)]
    pub fn core_0_area_dram0_0_wr_clr(&mut self) -> Core0AreaDram0_0WrClrW<'_, Core0IntrClrSpec> {
        Core0AreaDram0_0WrClrW::new(self, 1)
    }
    #[doc = "Bit 2 - reg_core_0_area_dram0_1_rd_clr"]
    #[inline(always)]
    pub fn core_0_area_dram0_1_rd_clr(&mut self) -> Core0AreaDram0_1RdClrW<'_, Core0IntrClrSpec> {
        Core0AreaDram0_1RdClrW::new(self, 2)
    }
    #[doc = "Bit 3 - reg_core_0_area_dram0_1_wr_clr"]
    #[inline(always)]
    pub fn core_0_area_dram0_1_wr_clr(&mut self) -> Core0AreaDram0_1WrClrW<'_, Core0IntrClrSpec> {
        Core0AreaDram0_1WrClrW::new(self, 3)
    }
    #[doc = "Bit 4 - reg_core_0_area_pif_0_rd_clr"]
    #[inline(always)]
    pub fn core_0_area_pif_0_rd_clr(&mut self) -> Core0AreaPif0RdClrW<'_, Core0IntrClrSpec> {
        Core0AreaPif0RdClrW::new(self, 4)
    }
    #[doc = "Bit 5 - reg_core_0_area_pif_0_wr_clr"]
    #[inline(always)]
    pub fn core_0_area_pif_0_wr_clr(&mut self) -> Core0AreaPif0WrClrW<'_, Core0IntrClrSpec> {
        Core0AreaPif0WrClrW::new(self, 5)
    }
    #[doc = "Bit 6 - reg_core_0_area_pif_1_rd_clr"]
    #[inline(always)]
    pub fn core_0_area_pif_1_rd_clr(&mut self) -> Core0AreaPif1RdClrW<'_, Core0IntrClrSpec> {
        Core0AreaPif1RdClrW::new(self, 6)
    }
    #[doc = "Bit 7 - reg_core_0_area_pif_1_wr_clr"]
    #[inline(always)]
    pub fn core_0_area_pif_1_wr_clr(&mut self) -> Core0AreaPif1WrClrW<'_, Core0IntrClrSpec> {
        Core0AreaPif1WrClrW::new(self, 7)
    }
    #[doc = "Bit 8 - reg_core_0_sp_spill_min_clr"]
    #[inline(always)]
    pub fn core_0_sp_spill_min_clr(&mut self) -> Core0SpSpillMinClrW<'_, Core0IntrClrSpec> {
        Core0SpSpillMinClrW::new(self, 8)
    }
    #[doc = "Bit 9 - reg_core_0_sp_spill_max_clr"]
    #[inline(always)]
    pub fn core_0_sp_spill_max_clr(&mut self) -> Core0SpSpillMaxClrW<'_, Core0IntrClrSpec> {
        Core0SpSpillMaxClrW::new(self, 9)
    }
    #[doc = "Bit 10 - reg_core_0_iram0_exception_monitor_clr"]
    #[inline(always)]
    pub fn core_0_iram0_exception_monitor_clr(&mut self) -> Core0Iram0ExceptionMonitorClrW<'_, Core0IntrClrSpec> {
        Core0Iram0ExceptionMonitorClrW::new(self, 10)
    }
    #[doc = "Bit 11 - reg_core_0_dram0_exception_monitor_clr"]
    #[inline(always)]
    pub fn core_0_dram0_exception_monitor_clr(&mut self) -> Core0Dram0ExceptionMonitorClrW<'_, Core0IntrClrSpec> {
        Core0Dram0ExceptionMonitorClrW::new(self, 11)
    }
}
#[doc = "ASSIST_DEBUG_CORE_0_INTR_CLR_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`core_0_intr_clr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`core_0_intr_clr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Core0IntrClrSpec;
impl crate::RegisterSpec for Core0IntrClrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`core_0_intr_clr::R`](R) reader structure"]
impl crate::Readable for Core0IntrClrSpec {}
#[doc = "`write(|w| ..)` method takes [`core_0_intr_clr::W`](W) writer structure"]
impl crate::Writable for Core0IntrClrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CORE_0_INTR_CLR to value 0"]
impl crate::Resettable for Core0IntrClrSpec {}
