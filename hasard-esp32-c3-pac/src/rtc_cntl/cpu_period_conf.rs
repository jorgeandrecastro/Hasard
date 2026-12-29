#[doc = "Register `CPU_PERIOD_CONF` reader"]
pub type R = crate::R<CpuPeriodConfSpec>;
#[doc = "Register `CPU_PERIOD_CONF` writer"]
pub type W = crate::W<CpuPeriodConfSpec>;
#[doc = "Field `CPUSEL_CONF` reader - CPU sel option"]
pub type CpuselConfR = crate::BitReader;
#[doc = "Field `CPUSEL_CONF` writer - CPU sel option"]
pub type CpuselConfW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CPUPERIOD_SEL` reader - CPU clk sel option"]
pub type CpuperiodSelR = crate::FieldReader;
#[doc = "Field `CPUPERIOD_SEL` writer - CPU clk sel option"]
pub type CpuperiodSelW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bit 29 - CPU sel option"]
    #[inline(always)]
    pub fn cpusel_conf(&self) -> CpuselConfR {
        CpuselConfR::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bits 30:31 - CPU clk sel option"]
    #[inline(always)]
    pub fn cpuperiod_sel(&self) -> CpuperiodSelR {
        CpuperiodSelR::new(((self.bits >> 30) & 3) as u8)
    }
}
impl W {
    #[doc = "Bit 29 - CPU sel option"]
    #[inline(always)]
    pub fn cpusel_conf(&mut self) -> CpuselConfW<'_, CpuPeriodConfSpec> {
        CpuselConfW::new(self, 29)
    }
    #[doc = "Bits 30:31 - CPU clk sel option"]
    #[inline(always)]
    pub fn cpuperiod_sel(&mut self) -> CpuperiodSelW<'_, CpuPeriodConfSpec> {
        CpuperiodSelW::new(self, 30)
    }
}
#[doc = "rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_period_conf::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_period_conf::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CpuPeriodConfSpec;
impl crate::RegisterSpec for CpuPeriodConfSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cpu_period_conf::R`](R) reader structure"]
impl crate::Readable for CpuPeriodConfSpec {}
#[doc = "`write(|w| ..)` method takes [`cpu_period_conf::W`](W) writer structure"]
impl crate::Writable for CpuPeriodConfSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CPU_PERIOD_CONF to value 0"]
impl crate::Resettable for CpuPeriodConfSpec {}
