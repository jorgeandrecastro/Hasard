#[doc = "Register `ctl1` reader"]
pub type R = crate::R<Ctl1Spec>;
#[doc = "Register `ctl1` writer"]
pub type W = crate::W<Ctl1Spec>;
#[doc = "Field `wpen` reader - < enable WIFI power"]
pub type WpenR = crate::BitReader;
#[doc = "Field `wpen` writer - < enable WIFI power"]
pub type WpenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `wpsleep` reader - < WIFI go to sleep"]
pub type WpsleepR = crate::BitReader;
#[doc = "Field `wpsleep` writer - < WIFI go to sleep"]
pub type WpsleepW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `wpwake` reader - < wakeup WIFI"]
pub type WpwakeR = crate::BitReader;
#[doc = "Field `wpwake` writer - < wakeup WIFI"]
pub type WpwakeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `sram1psleep` reader - < SRAM1 go to sleep"]
pub type Sram1psleepR = crate::BitReader;
#[doc = "Field `sram1psleep` writer - < SRAM1 go to sleep"]
pub type Sram1psleepW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `sram1pwake` reader - < wakeup SRAM1"]
pub type Sram1pwakeR = crate::BitReader;
#[doc = "Field `sram1pwake` writer - < wakeup SRAM1"]
pub type Sram1pwakeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `sram2psleep` reader - < SRAM2 go to sleep"]
pub type Sram2psleepR = crate::BitReader;
#[doc = "Field `sram2psleep` writer - < SRAM2 go to sleep"]
pub type Sram2psleepW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `sram2pwake` reader - < wakeup SRAM2"]
pub type Sram2pwakeR = crate::BitReader;
#[doc = "Field `sram2pwake` writer - < wakeup SRAM2"]
pub type Sram2pwakeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `sram3psleep` reader - < SRAM3 go to sleep"]
pub type Sram3psleepR = crate::BitReader;
#[doc = "Field `sram3psleep` writer - < SRAM3 go to sleep"]
pub type Sram3psleepW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `sram3pwake` reader - < wakeup SRAM3"]
pub type Sram3pwakeR = crate::BitReader;
#[doc = "Field `sram3pwake` writer - < wakeup SRAM3"]
pub type Sram3pwakeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `retdis` reader - < no retention register when WIFI power-off"]
pub type RetdisR = crate::BitReader;
#[doc = "Field `retdis` writer - < no retention register when WIFI power-off"]
pub type RetdisW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `wifi_lpds_on` reader - < WIFI auto lpds flow on"]
pub type WifiLpdsOnR = crate::BitReader;
#[doc = "Field `wifi_lpds_on` writer - < WIFI auto lpds flow on"]
pub type WifiLpdsOnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `wifi_sram_ret` reader - < WIFI sram enter retention mode when deepsleep & WIFI sleep"]
pub type WifiSramRetR = crate::BitReader;
#[doc = "Field `wifi_sram_ret` writer - < WIFI sram enter retention mode when deepsleep & WIFI sleep"]
pub type WifiSramRetW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `sram0psleep` reader - < SRAM0 go to sleep"]
pub type Sram0psleepR = crate::BitReader;
#[doc = "Field `sram0psleep` writer - < SRAM0 go to sleep"]
pub type Sram0psleepW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `sram0pwake` reader - < wakeup SRAM0"]
pub type Sram0pwakeR = crate::BitReader;
#[doc = "Field `sram0pwake` writer - < wakeup SRAM0"]
pub type Sram0pwakeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ble_sram_ret` reader - < BLE sram enter retention mode when deepsleep & BLE sleep"]
pub type BleSramRetR = crate::BitReader;
#[doc = "Field `ble_sram_ret` writer - < BLE sram enter retention mode when deepsleep & BLE sleep"]
pub type BleSramRetW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `blepsleep` reader - < BLE go to sleep"]
pub type BlepsleepR = crate::BitReader;
#[doc = "Field `blepsleep` writer - < BLE go to sleep"]
pub type BlepsleepW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `blepwake` reader - < wakeup BLE"]
pub type BlepwakeR = crate::BitReader;
#[doc = "Field `blepwake` writer - < wakeup BLE"]
pub type BlepwakeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ble_wakeup_req` reader - < BLE wakeup request"]
pub type BleWakeupReqR = crate::BitReader;
#[doc = "Field `ble_wakeup_req` writer - < BLE wakeup request"]
pub type BleWakeupReqW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 1 - < enable WIFI power"]
    #[inline(always)]
    pub fn wpen(&self) -> WpenR {
        WpenR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - < WIFI go to sleep"]
    #[inline(always)]
    pub fn wpsleep(&self) -> WpsleepR {
        WpsleepR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - < wakeup WIFI"]
    #[inline(always)]
    pub fn wpwake(&self) -> WpwakeR {
        WpwakeR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 5 - < SRAM1 go to sleep"]
    #[inline(always)]
    pub fn sram1psleep(&self) -> Sram1psleepR {
        Sram1psleepR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - < wakeup SRAM1"]
    #[inline(always)]
    pub fn sram1pwake(&self) -> Sram1pwakeR {
        Sram1pwakeR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 9 - < SRAM2 go to sleep"]
    #[inline(always)]
    pub fn sram2psleep(&self) -> Sram2psleepR {
        Sram2psleepR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - < wakeup SRAM2"]
    #[inline(always)]
    pub fn sram2pwake(&self) -> Sram2pwakeR {
        Sram2pwakeR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 13 - < SRAM3 go to sleep"]
    #[inline(always)]
    pub fn sram3psleep(&self) -> Sram3psleepR {
        Sram3psleepR::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - < wakeup SRAM3"]
    #[inline(always)]
    pub fn sram3pwake(&self) -> Sram3pwakeR {
        Sram3pwakeR::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 16 - < no retention register when WIFI power-off"]
    #[inline(always)]
    pub fn retdis(&self) -> RetdisR {
        RetdisR::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - < WIFI auto lpds flow on"]
    #[inline(always)]
    pub fn wifi_lpds_on(&self) -> WifiLpdsOnR {
        WifiLpdsOnR::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - < WIFI sram enter retention mode when deepsleep & WIFI sleep"]
    #[inline(always)]
    pub fn wifi_sram_ret(&self) -> WifiSramRetR {
        WifiSramRetR::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - < SRAM0 go to sleep"]
    #[inline(always)]
    pub fn sram0psleep(&self) -> Sram0psleepR {
        Sram0psleepR::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - < wakeup SRAM0"]
    #[inline(always)]
    pub fn sram0pwake(&self) -> Sram0pwakeR {
        Sram0pwakeR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - < BLE sram enter retention mode when deepsleep & BLE sleep"]
    #[inline(always)]
    pub fn ble_sram_ret(&self) -> BleSramRetR {
        BleSramRetR::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 23 - < BLE go to sleep"]
    #[inline(always)]
    pub fn blepsleep(&self) -> BlepsleepR {
        BlepsleepR::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - < wakeup BLE"]
    #[inline(always)]
    pub fn blepwake(&self) -> BlepwakeR {
        BlepwakeR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - < BLE wakeup request"]
    #[inline(always)]
    pub fn ble_wakeup_req(&self) -> BleWakeupReqR {
        BleWakeupReqR::new(((self.bits >> 25) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 1 - < enable WIFI power"]
    #[inline(always)]
    pub fn wpen(&mut self) -> WpenW<'_, Ctl1Spec> {
        WpenW::new(self, 1)
    }
    #[doc = "Bit 2 - < WIFI go to sleep"]
    #[inline(always)]
    pub fn wpsleep(&mut self) -> WpsleepW<'_, Ctl1Spec> {
        WpsleepW::new(self, 2)
    }
    #[doc = "Bit 3 - < wakeup WIFI"]
    #[inline(always)]
    pub fn wpwake(&mut self) -> WpwakeW<'_, Ctl1Spec> {
        WpwakeW::new(self, 3)
    }
    #[doc = "Bit 5 - < SRAM1 go to sleep"]
    #[inline(always)]
    pub fn sram1psleep(&mut self) -> Sram1psleepW<'_, Ctl1Spec> {
        Sram1psleepW::new(self, 5)
    }
    #[doc = "Bit 6 - < wakeup SRAM1"]
    #[inline(always)]
    pub fn sram1pwake(&mut self) -> Sram1pwakeW<'_, Ctl1Spec> {
        Sram1pwakeW::new(self, 6)
    }
    #[doc = "Bit 9 - < SRAM2 go to sleep"]
    #[inline(always)]
    pub fn sram2psleep(&mut self) -> Sram2psleepW<'_, Ctl1Spec> {
        Sram2psleepW::new(self, 9)
    }
    #[doc = "Bit 10 - < wakeup SRAM2"]
    #[inline(always)]
    pub fn sram2pwake(&mut self) -> Sram2pwakeW<'_, Ctl1Spec> {
        Sram2pwakeW::new(self, 10)
    }
    #[doc = "Bit 13 - < SRAM3 go to sleep"]
    #[inline(always)]
    pub fn sram3psleep(&mut self) -> Sram3psleepW<'_, Ctl1Spec> {
        Sram3psleepW::new(self, 13)
    }
    #[doc = "Bit 14 - < wakeup SRAM3"]
    #[inline(always)]
    pub fn sram3pwake(&mut self) -> Sram3pwakeW<'_, Ctl1Spec> {
        Sram3pwakeW::new(self, 14)
    }
    #[doc = "Bit 16 - < no retention register when WIFI power-off"]
    #[inline(always)]
    pub fn retdis(&mut self) -> RetdisW<'_, Ctl1Spec> {
        RetdisW::new(self, 16)
    }
    #[doc = "Bit 17 - < WIFI auto lpds flow on"]
    #[inline(always)]
    pub fn wifi_lpds_on(&mut self) -> WifiLpdsOnW<'_, Ctl1Spec> {
        WifiLpdsOnW::new(self, 17)
    }
    #[doc = "Bit 18 - < WIFI sram enter retention mode when deepsleep & WIFI sleep"]
    #[inline(always)]
    pub fn wifi_sram_ret(&mut self) -> WifiSramRetW<'_, Ctl1Spec> {
        WifiSramRetW::new(self, 18)
    }
    #[doc = "Bit 19 - < SRAM0 go to sleep"]
    #[inline(always)]
    pub fn sram0psleep(&mut self) -> Sram0psleepW<'_, Ctl1Spec> {
        Sram0psleepW::new(self, 19)
    }
    #[doc = "Bit 20 - < wakeup SRAM0"]
    #[inline(always)]
    pub fn sram0pwake(&mut self) -> Sram0pwakeW<'_, Ctl1Spec> {
        Sram0pwakeW::new(self, 20)
    }
    #[doc = "Bit 21 - < BLE sram enter retention mode when deepsleep & BLE sleep"]
    #[inline(always)]
    pub fn ble_sram_ret(&mut self) -> BleSramRetW<'_, Ctl1Spec> {
        BleSramRetW::new(self, 21)
    }
    #[doc = "Bit 23 - < BLE go to sleep"]
    #[inline(always)]
    pub fn blepsleep(&mut self) -> BlepsleepW<'_, Ctl1Spec> {
        BlepsleepW::new(self, 23)
    }
    #[doc = "Bit 24 - < wakeup BLE"]
    #[inline(always)]
    pub fn blepwake(&mut self) -> BlepwakeW<'_, Ctl1Spec> {
        BlepwakeW::new(self, 24)
    }
    #[doc = "Bit 25 - < BLE wakeup request"]
    #[inline(always)]
    pub fn ble_wakeup_req(&mut self) -> BleWakeupReqW<'_, Ctl1Spec> {
        BleWakeupReqW::new(self, 25)
    }
}
#[doc = "< PMU control register 1\n\nYou can [`read`](crate::Reg::read) this register and get [`ctl1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctl1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ctl1Spec;
impl crate::RegisterSpec for Ctl1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ctl1::R`](R) reader structure"]
impl crate::Readable for Ctl1Spec {}
#[doc = "`write(|w| ..)` method takes [`ctl1::W`](W) writer structure"]
impl crate::Writable for Ctl1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ctl1 to value 0"]
impl crate::Resettable for Ctl1Spec {}
