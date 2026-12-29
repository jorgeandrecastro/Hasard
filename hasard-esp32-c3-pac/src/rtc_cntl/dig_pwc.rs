#[doc = "Register `DIG_PWC` reader"]
pub type R = crate::R<DigPwcSpec>;
#[doc = "Register `DIG_PWC` writer"]
pub type W = crate::W<DigPwcSpec>;
#[doc = "Field `VDD_SPI_PWR_DRV` reader - vdd_spi drv's software value"]
pub type VddSpiPwrDrvR = crate::FieldReader;
#[doc = "Field `VDD_SPI_PWR_DRV` writer - vdd_spi drv's software value"]
pub type VddSpiPwrDrvW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `VDD_SPI_PWR_FORCE` reader - vdd_spi drv use software value"]
pub type VddSpiPwrForceR = crate::BitReader;
#[doc = "Field `VDD_SPI_PWR_FORCE` writer - vdd_spi drv use software value"]
pub type VddSpiPwrForceW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `LSLP_MEM_FORCE_PD` reader - memories in digital core force PD in sleep"]
pub type LslpMemForcePdR = crate::BitReader;
#[doc = "Field `LSLP_MEM_FORCE_PD` writer - memories in digital core force PD in sleep"]
pub type LslpMemForcePdW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `LSLP_MEM_FORCE_PU` reader - memories in digital core force PU in sleep"]
pub type LslpMemForcePuR = crate::BitReader;
#[doc = "Field `LSLP_MEM_FORCE_PU` writer - memories in digital core force PU in sleep"]
pub type LslpMemForcePuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `BT_FORCE_PD` reader - bt force power down"]
pub type BtForcePdR = crate::BitReader;
#[doc = "Field `BT_FORCE_PD` writer - bt force power down"]
pub type BtForcePdW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `BT_FORCE_PU` reader - bt force power up"]
pub type BtForcePuR = crate::BitReader;
#[doc = "Field `BT_FORCE_PU` writer - bt force power up"]
pub type BtForcePuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `DG_PERI_FORCE_PD` reader - digital peri force power down"]
pub type DgPeriForcePdR = crate::BitReader;
#[doc = "Field `DG_PERI_FORCE_PD` writer - digital peri force power down"]
pub type DgPeriForcePdW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `DG_PERI_FORCE_PU` reader - digital peri force power up"]
pub type DgPeriForcePuR = crate::BitReader;
#[doc = "Field `DG_PERI_FORCE_PU` writer - digital peri force power up"]
pub type DgPeriForcePuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FASTMEM_FORCE_LPD` reader - fastmemory retention mode in sleep"]
pub type FastmemForceLpdR = crate::BitReader;
#[doc = "Field `FASTMEM_FORCE_LPD` writer - fastmemory retention mode in sleep"]
pub type FastmemForceLpdW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FASTMEM_FORCE_LPU` reader - fastmemory donlt entry retention mode in sleep"]
pub type FastmemForceLpuR = crate::BitReader;
#[doc = "Field `FASTMEM_FORCE_LPU` writer - fastmemory donlt entry retention mode in sleep"]
pub type FastmemForceLpuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `WIFI_FORCE_PD` reader - wifi force power down"]
pub type WifiForcePdR = crate::BitReader;
#[doc = "Field `WIFI_FORCE_PD` writer - wifi force power down"]
pub type WifiForcePdW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `WIFI_FORCE_PU` reader - wifi force power up"]
pub type WifiForcePuR = crate::BitReader;
#[doc = "Field `WIFI_FORCE_PU` writer - wifi force power up"]
pub type WifiForcePuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `DG_WRAP_FORCE_PD` reader - digital core force power down"]
pub type DgWrapForcePdR = crate::BitReader;
#[doc = "Field `DG_WRAP_FORCE_PD` writer - digital core force power down"]
pub type DgWrapForcePdW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `DG_WRAP_FORCE_PU` reader - digital core force power up"]
pub type DgWrapForcePuR = crate::BitReader;
#[doc = "Field `DG_WRAP_FORCE_PU` writer - digital core force power up"]
pub type DgWrapForcePuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CPU_TOP_FORCE_PD` reader - cpu core force power down"]
pub type CpuTopForcePdR = crate::BitReader;
#[doc = "Field `CPU_TOP_FORCE_PD` writer - cpu core force power down"]
pub type CpuTopForcePdW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CPU_TOP_FORCE_PU` reader - cpu force power up"]
pub type CpuTopForcePuR = crate::BitReader;
#[doc = "Field `CPU_TOP_FORCE_PU` writer - cpu force power up"]
pub type CpuTopForcePuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `BT_PD_EN` reader - enable power down bt in sleep"]
pub type BtPdEnR = crate::BitReader;
#[doc = "Field `BT_PD_EN` writer - enable power down bt in sleep"]
pub type BtPdEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `DG_PERI_PD_EN` reader - enable power down digital peri in sleep"]
pub type DgPeriPdEnR = crate::BitReader;
#[doc = "Field `DG_PERI_PD_EN` writer - enable power down digital peri in sleep"]
pub type DgPeriPdEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CPU_TOP_PD_EN` reader - enable power down cpu in sleep"]
pub type CpuTopPdEnR = crate::BitReader;
#[doc = "Field `CPU_TOP_PD_EN` writer - enable power down cpu in sleep"]
pub type CpuTopPdEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `WIFI_PD_EN` reader - enable power down wifi in sleep"]
pub type WifiPdEnR = crate::BitReader;
#[doc = "Field `WIFI_PD_EN` writer - enable power down wifi in sleep"]
pub type WifiPdEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `DG_WRAP_PD_EN` reader - enable power down digital wrap in sleep"]
pub type DgWrapPdEnR = crate::BitReader;
#[doc = "Field `DG_WRAP_PD_EN` writer - enable power down digital wrap in sleep"]
pub type DgWrapPdEnW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:1 - vdd_spi drv's software value"]
    #[inline(always)]
    pub fn vdd_spi_pwr_drv(&self) -> VddSpiPwrDrvR {
        VddSpiPwrDrvR::new((self.bits & 3) as u8)
    }
    #[doc = "Bit 2 - vdd_spi drv use software value"]
    #[inline(always)]
    pub fn vdd_spi_pwr_force(&self) -> VddSpiPwrForceR {
        VddSpiPwrForceR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - memories in digital core force PD in sleep"]
    #[inline(always)]
    pub fn lslp_mem_force_pd(&self) -> LslpMemForcePdR {
        LslpMemForcePdR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - memories in digital core force PU in sleep"]
    #[inline(always)]
    pub fn lslp_mem_force_pu(&self) -> LslpMemForcePuR {
        LslpMemForcePuR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 11 - bt force power down"]
    #[inline(always)]
    pub fn bt_force_pd(&self) -> BtForcePdR {
        BtForcePdR::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - bt force power up"]
    #[inline(always)]
    pub fn bt_force_pu(&self) -> BtForcePuR {
        BtForcePuR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - digital peri force power down"]
    #[inline(always)]
    pub fn dg_peri_force_pd(&self) -> DgPeriForcePdR {
        DgPeriForcePdR::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - digital peri force power up"]
    #[inline(always)]
    pub fn dg_peri_force_pu(&self) -> DgPeriForcePuR {
        DgPeriForcePuR::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - fastmemory retention mode in sleep"]
    #[inline(always)]
    pub fn fastmem_force_lpd(&self) -> FastmemForceLpdR {
        FastmemForceLpdR::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - fastmemory donlt entry retention mode in sleep"]
    #[inline(always)]
    pub fn fastmem_force_lpu(&self) -> FastmemForceLpuR {
        FastmemForceLpuR::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - wifi force power down"]
    #[inline(always)]
    pub fn wifi_force_pd(&self) -> WifiForcePdR {
        WifiForcePdR::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - wifi force power up"]
    #[inline(always)]
    pub fn wifi_force_pu(&self) -> WifiForcePuR {
        WifiForcePuR::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - digital core force power down"]
    #[inline(always)]
    pub fn dg_wrap_force_pd(&self) -> DgWrapForcePdR {
        DgWrapForcePdR::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - digital core force power up"]
    #[inline(always)]
    pub fn dg_wrap_force_pu(&self) -> DgWrapForcePuR {
        DgWrapForcePuR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - cpu core force power down"]
    #[inline(always)]
    pub fn cpu_top_force_pd(&self) -> CpuTopForcePdR {
        CpuTopForcePdR::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - cpu force power up"]
    #[inline(always)]
    pub fn cpu_top_force_pu(&self) -> CpuTopForcePuR {
        CpuTopForcePuR::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 27 - enable power down bt in sleep"]
    #[inline(always)]
    pub fn bt_pd_en(&self) -> BtPdEnR {
        BtPdEnR::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - enable power down digital peri in sleep"]
    #[inline(always)]
    pub fn dg_peri_pd_en(&self) -> DgPeriPdEnR {
        DgPeriPdEnR::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - enable power down cpu in sleep"]
    #[inline(always)]
    pub fn cpu_top_pd_en(&self) -> CpuTopPdEnR {
        CpuTopPdEnR::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - enable power down wifi in sleep"]
    #[inline(always)]
    pub fn wifi_pd_en(&self) -> WifiPdEnR {
        WifiPdEnR::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - enable power down digital wrap in sleep"]
    #[inline(always)]
    pub fn dg_wrap_pd_en(&self) -> DgWrapPdEnR {
        DgWrapPdEnR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:1 - vdd_spi drv's software value"]
    #[inline(always)]
    pub fn vdd_spi_pwr_drv(&mut self) -> VddSpiPwrDrvW<'_, DigPwcSpec> {
        VddSpiPwrDrvW::new(self, 0)
    }
    #[doc = "Bit 2 - vdd_spi drv use software value"]
    #[inline(always)]
    pub fn vdd_spi_pwr_force(&mut self) -> VddSpiPwrForceW<'_, DigPwcSpec> {
        VddSpiPwrForceW::new(self, 2)
    }
    #[doc = "Bit 3 - memories in digital core force PD in sleep"]
    #[inline(always)]
    pub fn lslp_mem_force_pd(&mut self) -> LslpMemForcePdW<'_, DigPwcSpec> {
        LslpMemForcePdW::new(self, 3)
    }
    #[doc = "Bit 4 - memories in digital core force PU in sleep"]
    #[inline(always)]
    pub fn lslp_mem_force_pu(&mut self) -> LslpMemForcePuW<'_, DigPwcSpec> {
        LslpMemForcePuW::new(self, 4)
    }
    #[doc = "Bit 11 - bt force power down"]
    #[inline(always)]
    pub fn bt_force_pd(&mut self) -> BtForcePdW<'_, DigPwcSpec> {
        BtForcePdW::new(self, 11)
    }
    #[doc = "Bit 12 - bt force power up"]
    #[inline(always)]
    pub fn bt_force_pu(&mut self) -> BtForcePuW<'_, DigPwcSpec> {
        BtForcePuW::new(self, 12)
    }
    #[doc = "Bit 13 - digital peri force power down"]
    #[inline(always)]
    pub fn dg_peri_force_pd(&mut self) -> DgPeriForcePdW<'_, DigPwcSpec> {
        DgPeriForcePdW::new(self, 13)
    }
    #[doc = "Bit 14 - digital peri force power up"]
    #[inline(always)]
    pub fn dg_peri_force_pu(&mut self) -> DgPeriForcePuW<'_, DigPwcSpec> {
        DgPeriForcePuW::new(self, 14)
    }
    #[doc = "Bit 15 - fastmemory retention mode in sleep"]
    #[inline(always)]
    pub fn fastmem_force_lpd(&mut self) -> FastmemForceLpdW<'_, DigPwcSpec> {
        FastmemForceLpdW::new(self, 15)
    }
    #[doc = "Bit 16 - fastmemory donlt entry retention mode in sleep"]
    #[inline(always)]
    pub fn fastmem_force_lpu(&mut self) -> FastmemForceLpuW<'_, DigPwcSpec> {
        FastmemForceLpuW::new(self, 16)
    }
    #[doc = "Bit 17 - wifi force power down"]
    #[inline(always)]
    pub fn wifi_force_pd(&mut self) -> WifiForcePdW<'_, DigPwcSpec> {
        WifiForcePdW::new(self, 17)
    }
    #[doc = "Bit 18 - wifi force power up"]
    #[inline(always)]
    pub fn wifi_force_pu(&mut self) -> WifiForcePuW<'_, DigPwcSpec> {
        WifiForcePuW::new(self, 18)
    }
    #[doc = "Bit 19 - digital core force power down"]
    #[inline(always)]
    pub fn dg_wrap_force_pd(&mut self) -> DgWrapForcePdW<'_, DigPwcSpec> {
        DgWrapForcePdW::new(self, 19)
    }
    #[doc = "Bit 20 - digital core force power up"]
    #[inline(always)]
    pub fn dg_wrap_force_pu(&mut self) -> DgWrapForcePuW<'_, DigPwcSpec> {
        DgWrapForcePuW::new(self, 20)
    }
    #[doc = "Bit 21 - cpu core force power down"]
    #[inline(always)]
    pub fn cpu_top_force_pd(&mut self) -> CpuTopForcePdW<'_, DigPwcSpec> {
        CpuTopForcePdW::new(self, 21)
    }
    #[doc = "Bit 22 - cpu force power up"]
    #[inline(always)]
    pub fn cpu_top_force_pu(&mut self) -> CpuTopForcePuW<'_, DigPwcSpec> {
        CpuTopForcePuW::new(self, 22)
    }
    #[doc = "Bit 27 - enable power down bt in sleep"]
    #[inline(always)]
    pub fn bt_pd_en(&mut self) -> BtPdEnW<'_, DigPwcSpec> {
        BtPdEnW::new(self, 27)
    }
    #[doc = "Bit 28 - enable power down digital peri in sleep"]
    #[inline(always)]
    pub fn dg_peri_pd_en(&mut self) -> DgPeriPdEnW<'_, DigPwcSpec> {
        DgPeriPdEnW::new(self, 28)
    }
    #[doc = "Bit 29 - enable power down cpu in sleep"]
    #[inline(always)]
    pub fn cpu_top_pd_en(&mut self) -> CpuTopPdEnW<'_, DigPwcSpec> {
        CpuTopPdEnW::new(self, 29)
    }
    #[doc = "Bit 30 - enable power down wifi in sleep"]
    #[inline(always)]
    pub fn wifi_pd_en(&mut self) -> WifiPdEnW<'_, DigPwcSpec> {
        WifiPdEnW::new(self, 30)
    }
    #[doc = "Bit 31 - enable power down digital wrap in sleep"]
    #[inline(always)]
    pub fn dg_wrap_pd_en(&mut self) -> DgWrapPdEnW<'_, DigPwcSpec> {
        DgWrapPdEnW::new(self, 31)
    }
}
#[doc = "rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`dig_pwc::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dig_pwc::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DigPwcSpec;
impl crate::RegisterSpec for DigPwcSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dig_pwc::R`](R) reader structure"]
impl crate::Readable for DigPwcSpec {}
#[doc = "`write(|w| ..)` method takes [`dig_pwc::W`](W) writer structure"]
impl crate::Writable for DigPwcSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DIG_PWC to value 0x0055_5010"]
impl crate::Resettable for DigPwcSpec {
    const RESET_VALUE: u32 = 0x0055_5010;
}
