#[doc = "Register `CPU_PER_CONF` reader"]
pub type R = crate::R<CpuPerConfSpec>;
#[doc = "Register `CPU_PER_CONF` writer"]
pub type W = crate::W<CpuPerConfSpec>;
#[doc = "Field `CPUPERIOD_SEL` reader - reg_cpuperiod_sel"]
pub type CpuperiodSelR = crate::FieldReader;
#[doc = "Field `CPUPERIOD_SEL` writer - reg_cpuperiod_sel"]
pub type CpuperiodSelW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `PLL_FREQ_SEL` reader - reg_pll_freq_sel"]
pub type PllFreqSelR = crate::BitReader;
#[doc = "Field `PLL_FREQ_SEL` writer - reg_pll_freq_sel"]
pub type PllFreqSelW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CPU_WAIT_MODE_FORCE_ON` reader - reg_cpu_wait_mode_force_on"]
pub type CpuWaitModeForceOnR = crate::BitReader;
#[doc = "Field `CPU_WAIT_MODE_FORCE_ON` writer - reg_cpu_wait_mode_force_on"]
pub type CpuWaitModeForceOnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CPU_WAITI_DELAY_NUM` reader - reg_cpu_waiti_delay_num"]
pub type CpuWaitiDelayNumR = crate::FieldReader;
#[doc = "Field `CPU_WAITI_DELAY_NUM` writer - reg_cpu_waiti_delay_num"]
pub type CpuWaitiDelayNumW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
impl R {
    #[doc = "Bits 0:1 - reg_cpuperiod_sel"]
    #[inline(always)]
    pub fn cpuperiod_sel(&self) -> CpuperiodSelR {
        CpuperiodSelR::new((self.bits & 3) as u8)
    }
    #[doc = "Bit 2 - reg_pll_freq_sel"]
    #[inline(always)]
    pub fn pll_freq_sel(&self) -> PllFreqSelR {
        PllFreqSelR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - reg_cpu_wait_mode_force_on"]
    #[inline(always)]
    pub fn cpu_wait_mode_force_on(&self) -> CpuWaitModeForceOnR {
        CpuWaitModeForceOnR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bits 4:7 - reg_cpu_waiti_delay_num"]
    #[inline(always)]
    pub fn cpu_waiti_delay_num(&self) -> CpuWaitiDelayNumR {
        CpuWaitiDelayNumR::new(((self.bits >> 4) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:1 - reg_cpuperiod_sel"]
    #[inline(always)]
    pub fn cpuperiod_sel(&mut self) -> CpuperiodSelW<'_, CpuPerConfSpec> {
        CpuperiodSelW::new(self, 0)
    }
    #[doc = "Bit 2 - reg_pll_freq_sel"]
    #[inline(always)]
    pub fn pll_freq_sel(&mut self) -> PllFreqSelW<'_, CpuPerConfSpec> {
        PllFreqSelW::new(self, 2)
    }
    #[doc = "Bit 3 - reg_cpu_wait_mode_force_on"]
    #[inline(always)]
    pub fn cpu_wait_mode_force_on(&mut self) -> CpuWaitModeForceOnW<'_, CpuPerConfSpec> {
        CpuWaitModeForceOnW::new(self, 3)
    }
    #[doc = "Bits 4:7 - reg_cpu_waiti_delay_num"]
    #[inline(always)]
    pub fn cpu_waiti_delay_num(&mut self) -> CpuWaitiDelayNumW<'_, CpuPerConfSpec> {
        CpuWaitiDelayNumW::new(self, 4)
    }
}
#[doc = "cpu clock config register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_per_conf::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_per_conf::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CpuPerConfSpec;
impl crate::RegisterSpec for CpuPerConfSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cpu_per_conf::R`](R) reader structure"]
impl crate::Readable for CpuPerConfSpec {}
#[doc = "`write(|w| ..)` method takes [`cpu_per_conf::W`](W) writer structure"]
impl crate::Writable for CpuPerConfSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CPU_PER_CONF to value 0x0c"]
impl crate::Resettable for CpuPerConfSpec {
    const RESET_VALUE: u32 = 0x0c;
}
