#[doc = "Register `pmu_status` reader"]
pub type R = crate::R<PmuStatusSpec>;
#[doc = "Register `pmu_status` writer"]
pub type W = crate::W<PmuStatusSpec>;
#[doc = "Field `pmu_modem_power_down_bit` reader - "]
pub type PmuModemPowerDownBitR = crate::BitReader;
#[doc = "Field `pmu_modem_power_down_bit` writer - "]
pub type PmuModemPowerDownBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pmu_mac_power_down_bit` reader - "]
pub type PmuMacPowerDownBitR = crate::BitReader;
#[doc = "Field `pmu_mac_power_down_bit` writer - "]
pub type PmuMacPowerDownBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pmu_ble_power_down_bit` reader - "]
pub type PmuBlePowerDownBitR = crate::BitReader;
#[doc = "Field `pmu_ble_power_down_bit` writer - "]
pub type PmuBlePowerDownBitW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn pmu_modem_power_down_bit(&self) -> PmuModemPowerDownBitR {
        PmuModemPowerDownBitR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn pmu_mac_power_down_bit(&self) -> PmuMacPowerDownBitR {
        PmuMacPowerDownBitR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn pmu_ble_power_down_bit(&self) -> PmuBlePowerDownBitR {
        PmuBlePowerDownBitR::new(((self.bits >> 4) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn pmu_modem_power_down_bit(&mut self) -> PmuModemPowerDownBitW<'_, PmuStatusSpec> {
        PmuModemPowerDownBitW::new(self, 2)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn pmu_mac_power_down_bit(&mut self) -> PmuMacPowerDownBitW<'_, PmuStatusSpec> {
        PmuMacPowerDownBitW::new(self, 3)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn pmu_ble_power_down_bit(&mut self) -> PmuBlePowerDownBitW<'_, PmuStatusSpec> {
        PmuBlePowerDownBitW::new(self, 4)
    }
}
#[doc = "pmu_status register\n\nYou can [`read`](crate::Reg::read) this register and get [`pmu_status::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pmu_status::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PmuStatusSpec;
impl crate::RegisterSpec for PmuStatusSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pmu_status::R`](R) reader structure"]
impl crate::Readable for PmuStatusSpec {}
#[doc = "`write(|w| ..)` method takes [`pmu_status::W`](W) writer structure"]
impl crate::Writable for PmuStatusSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets pmu_status to value 0"]
impl crate::Resettable for PmuStatusSpec {}
