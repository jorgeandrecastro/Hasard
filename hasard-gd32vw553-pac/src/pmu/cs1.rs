#[doc = "Register `cs1` reader"]
pub type R = crate::R<Cs1Spec>;
#[doc = "Register `cs1` writer"]
pub type W = crate::W<Cs1Spec>;
#[doc = "Field `wps_sleep` reader - < WIFI is in sleep state"]
pub type WpsSleepR = crate::BitReader;
#[doc = "Field `wps_sleep` writer - < WIFI is in sleep state"]
pub type WpsSleepW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `wps_active` reader - < WIFI is in active state"]
pub type WpsActiveR = crate::BitReader;
#[doc = "Field `wps_active` writer - < WIFI is in active state"]
pub type WpsActiveW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ble_power_state` reader - < BLE power status"]
pub type BlePowerStateR = crate::BitReader;
#[doc = "Field `ble_power_state` writer - < BLE power status"]
pub type BlePowerStateW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `sram1ps_sleep` reader - < SRAM1 is in sleep state"]
pub type Sram1psSleepR = crate::BitReader;
#[doc = "Field `sram1ps_sleep` writer - < SRAM1 is in sleep state"]
pub type Sram1psSleepW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `sram1ps_active` reader - < SRAM1 is in active state"]
pub type Sram1psActiveR = crate::BitReader;
#[doc = "Field `sram1ps_active` writer - < SRAM1 is in active state"]
pub type Sram1psActiveW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `sram0ps_sleep` reader - < SRAM0 is in sleep state"]
pub type Sram0psSleepR = crate::BitReader;
#[doc = "Field `sram0ps_sleep` writer - < SRAM0 is in sleep state"]
pub type Sram0psSleepW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `sram0ps_active` reader - < SRAM0 is in active state"]
pub type Sram0psActiveR = crate::BitReader;
#[doc = "Field `sram0ps_active` writer - < SRAM0 is in active state"]
pub type Sram0psActiveW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `sram2ps_sleep` reader - < SRAM2 is in sleep state"]
pub type Sram2psSleepR = crate::BitReader;
#[doc = "Field `sram2ps_sleep` writer - < SRAM2 is in sleep state"]
pub type Sram2psSleepW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `sram2ps_active` reader - < SRAM2 is in active state"]
pub type Sram2psActiveR = crate::BitReader;
#[doc = "Field `sram2ps_active` writer - < SRAM2 is in active state"]
pub type Sram2psActiveW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `sram3ps_sleep` reader - < SRAM3 is in sleep state"]
pub type Sram3psSleepR = crate::BitReader;
#[doc = "Field `sram3ps_sleep` writer - < SRAM3 is in sleep state"]
pub type Sram3psSleepW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `sram3ps_active` reader - < SRAM3 is in active state"]
pub type Sram3psActiveR = crate::BitReader;
#[doc = "Field `sram3ps_active` writer - < SRAM3 is in active state"]
pub type Sram3psActiveW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `bleps_sleep` reader - < BLE is in sleep state"]
pub type BlepsSleepR = crate::BitReader;
#[doc = "Field `bleps_sleep` writer - < BLE is in sleep state"]
pub type BlepsSleepW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `bleps_active` reader - < BLE is in active state"]
pub type BlepsActiveR = crate::BitReader;
#[doc = "Field `bleps_active` writer - < BLE is in active state"]
pub type BlepsActiveW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 2 - < WIFI is in sleep state"]
    #[inline(always)]
    pub fn wps_sleep(&self) -> WpsSleepR {
        WpsSleepR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - < WIFI is in active state"]
    #[inline(always)]
    pub fn wps_active(&self) -> WpsActiveR {
        WpsActiveR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - < BLE power status"]
    #[inline(always)]
    pub fn ble_power_state(&self) -> BlePowerStateR {
        BlePowerStateR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - < SRAM1 is in sleep state"]
    #[inline(always)]
    pub fn sram1ps_sleep(&self) -> Sram1psSleepR {
        Sram1psSleepR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - < SRAM1 is in active state"]
    #[inline(always)]
    pub fn sram1ps_active(&self) -> Sram1psActiveR {
        Sram1psActiveR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - < SRAM0 is in sleep state"]
    #[inline(always)]
    pub fn sram0ps_sleep(&self) -> Sram0psSleepR {
        Sram0psSleepR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - < SRAM0 is in active state"]
    #[inline(always)]
    pub fn sram0ps_active(&self) -> Sram0psActiveR {
        Sram0psActiveR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - < SRAM2 is in sleep state"]
    #[inline(always)]
    pub fn sram2ps_sleep(&self) -> Sram2psSleepR {
        Sram2psSleepR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - < SRAM2 is in active state"]
    #[inline(always)]
    pub fn sram2ps_active(&self) -> Sram2psActiveR {
        Sram2psActiveR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 13 - < SRAM3 is in sleep state"]
    #[inline(always)]
    pub fn sram3ps_sleep(&self) -> Sram3psSleepR {
        Sram3psSleepR::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - < SRAM3 is in active state"]
    #[inline(always)]
    pub fn sram3ps_active(&self) -> Sram3psActiveR {
        Sram3psActiveR::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 16 - < BLE is in sleep state"]
    #[inline(always)]
    pub fn bleps_sleep(&self) -> BlepsSleepR {
        BlepsSleepR::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - < BLE is in active state"]
    #[inline(always)]
    pub fn bleps_active(&self) -> BlepsActiveR {
        BlepsActiveR::new(((self.bits >> 17) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 2 - < WIFI is in sleep state"]
    #[inline(always)]
    pub fn wps_sleep(&mut self) -> WpsSleepW<'_, Cs1Spec> {
        WpsSleepW::new(self, 2)
    }
    #[doc = "Bit 3 - < WIFI is in active state"]
    #[inline(always)]
    pub fn wps_active(&mut self) -> WpsActiveW<'_, Cs1Spec> {
        WpsActiveW::new(self, 3)
    }
    #[doc = "Bit 4 - < BLE power status"]
    #[inline(always)]
    pub fn ble_power_state(&mut self) -> BlePowerStateW<'_, Cs1Spec> {
        BlePowerStateW::new(self, 4)
    }
    #[doc = "Bit 5 - < SRAM1 is in sleep state"]
    #[inline(always)]
    pub fn sram1ps_sleep(&mut self) -> Sram1psSleepW<'_, Cs1Spec> {
        Sram1psSleepW::new(self, 5)
    }
    #[doc = "Bit 6 - < SRAM1 is in active state"]
    #[inline(always)]
    pub fn sram1ps_active(&mut self) -> Sram1psActiveW<'_, Cs1Spec> {
        Sram1psActiveW::new(self, 6)
    }
    #[doc = "Bit 7 - < SRAM0 is in sleep state"]
    #[inline(always)]
    pub fn sram0ps_sleep(&mut self) -> Sram0psSleepW<'_, Cs1Spec> {
        Sram0psSleepW::new(self, 7)
    }
    #[doc = "Bit 8 - < SRAM0 is in active state"]
    #[inline(always)]
    pub fn sram0ps_active(&mut self) -> Sram0psActiveW<'_, Cs1Spec> {
        Sram0psActiveW::new(self, 8)
    }
    #[doc = "Bit 9 - < SRAM2 is in sleep state"]
    #[inline(always)]
    pub fn sram2ps_sleep(&mut self) -> Sram2psSleepW<'_, Cs1Spec> {
        Sram2psSleepW::new(self, 9)
    }
    #[doc = "Bit 10 - < SRAM2 is in active state"]
    #[inline(always)]
    pub fn sram2ps_active(&mut self) -> Sram2psActiveW<'_, Cs1Spec> {
        Sram2psActiveW::new(self, 10)
    }
    #[doc = "Bit 13 - < SRAM3 is in sleep state"]
    #[inline(always)]
    pub fn sram3ps_sleep(&mut self) -> Sram3psSleepW<'_, Cs1Spec> {
        Sram3psSleepW::new(self, 13)
    }
    #[doc = "Bit 14 - < SRAM3 is in active state"]
    #[inline(always)]
    pub fn sram3ps_active(&mut self) -> Sram3psActiveW<'_, Cs1Spec> {
        Sram3psActiveW::new(self, 14)
    }
    #[doc = "Bit 16 - < BLE is in sleep state"]
    #[inline(always)]
    pub fn bleps_sleep(&mut self) -> BlepsSleepW<'_, Cs1Spec> {
        BlepsSleepW::new(self, 16)
    }
    #[doc = "Bit 17 - < BLE is in active state"]
    #[inline(always)]
    pub fn bleps_active(&mut self) -> BlepsActiveW<'_, Cs1Spec> {
        BlepsActiveW::new(self, 17)
    }
}
#[doc = "< PMU control and status register 1\n\nYou can [`read`](crate::Reg::read) this register and get [`cs1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cs1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Cs1Spec;
impl crate::RegisterSpec for Cs1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cs1::R`](R) reader structure"]
impl crate::Readable for Cs1Spec {}
#[doc = "`write(|w| ..)` method takes [`cs1::W`](W) writer structure"]
impl crate::Writable for Cs1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets cs1 to value 0"]
impl crate::Resettable for Cs1Spec {}
