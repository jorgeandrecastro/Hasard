#[doc = "Register `wifi_pll_cfg14` reader"]
pub type R = crate::R<WifiPllCfg14Spec>;
#[doc = "Register `wifi_pll_cfg14` writer"]
pub type W = crate::W<WifiPllCfg14Spec>;
#[doc = "Field `wifipll_resv` reader - "]
pub type WifipllResvR = crate::FieldReader<u16>;
#[doc = "Field `wifipll_resv` writer - "]
pub type WifipllResvW<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
#[doc = "Field `sscdiv_dl_ctrl` reader - "]
pub type SscdivDlCtrlR = crate::BitReader;
#[doc = "Field `sscdiv_dl_ctrl` writer - "]
pub type SscdivDlCtrlW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `usbpll_dl_ctrl` reader - "]
pub type UsbpllDlCtrlR = crate::BitReader;
#[doc = "Field `usbpll_dl_ctrl` writer - "]
pub type UsbpllDlCtrlW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `wifipll_dl_ctrl_30` reader - "]
pub type WifipllDlCtrl30R = crate::BitReader;
#[doc = "Field `wifipll_dl_ctrl_30` writer - "]
pub type WifipllDlCtrl30W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `wifipll_dl_ctrl_20` reader - "]
pub type WifipllDlCtrl20R = crate::BitReader;
#[doc = "Field `wifipll_dl_ctrl_20` writer - "]
pub type WifipllDlCtrl20W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `wifipll_dl_ctrl_12` reader - "]
pub type WifipllDlCtrl12R = crate::BitReader;
#[doc = "Field `wifipll_dl_ctrl_12` writer - "]
pub type WifipllDlCtrl12W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `wifipll_dl_ctrl_10` reader - "]
pub type WifipllDlCtrl10R = crate::BitReader;
#[doc = "Field `wifipll_dl_ctrl_10` writer - "]
pub type WifipllDlCtrl10W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `wifipll_dl_ctrl_8` reader - "]
pub type WifipllDlCtrl8R = crate::BitReader;
#[doc = "Field `wifipll_dl_ctrl_8` writer - "]
pub type WifipllDlCtrl8W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `wifipll_dl_ctrl_6_rf` reader - "]
pub type WifipllDlCtrl6RfR = crate::BitReader;
#[doc = "Field `wifipll_dl_ctrl_6_rf` writer - "]
pub type WifipllDlCtrl6RfW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `wifipll_dl_ctrl_6` reader - "]
pub type WifipllDlCtrl6R = crate::BitReader;
#[doc = "Field `wifipll_dl_ctrl_6` writer - "]
pub type WifipllDlCtrl6W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `wifipll_dl_ctrl_5` reader - "]
pub type WifipllDlCtrl5R = crate::BitReader;
#[doc = "Field `wifipll_dl_ctrl_5` writer - "]
pub type WifipllDlCtrl5W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `wifipll_dl_ctrl_4` reader - "]
pub type WifipllDlCtrl4R = crate::BitReader;
#[doc = "Field `wifipll_dl_ctrl_4` writer - "]
pub type WifipllDlCtrl4W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `wifipll_dl_ctrl_3_rf` reader - "]
pub type WifipllDlCtrl3RfR = crate::BitReader;
#[doc = "Field `wifipll_dl_ctrl_3_rf` writer - "]
pub type WifipllDlCtrl3RfW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `wifipll_dl_ctrl_3` reader - "]
pub type WifipllDlCtrl3R = crate::BitReader;
#[doc = "Field `wifipll_dl_ctrl_3` writer - "]
pub type WifipllDlCtrl3W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:15"]
    #[inline(always)]
    pub fn wifipll_resv(&self) -> WifipllResvR {
        WifipllResvR::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn sscdiv_dl_ctrl(&self) -> SscdivDlCtrlR {
        SscdivDlCtrlR::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn usbpll_dl_ctrl(&self) -> UsbpllDlCtrlR {
        UsbpllDlCtrlR::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18"]
    #[inline(always)]
    pub fn wifipll_dl_ctrl_30(&self) -> WifipllDlCtrl30R {
        WifipllDlCtrl30R::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19"]
    #[inline(always)]
    pub fn wifipll_dl_ctrl_20(&self) -> WifipllDlCtrl20R {
        WifipllDlCtrl20R::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn wifipll_dl_ctrl_12(&self) -> WifipllDlCtrl12R {
        WifipllDlCtrl12R::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn wifipll_dl_ctrl_10(&self) -> WifipllDlCtrl10R {
        WifipllDlCtrl10R::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn wifipll_dl_ctrl_8(&self) -> WifipllDlCtrl8R {
        WifipllDlCtrl8R::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23"]
    #[inline(always)]
    pub fn wifipll_dl_ctrl_6_rf(&self) -> WifipllDlCtrl6RfR {
        WifipllDlCtrl6RfR::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn wifipll_dl_ctrl_6(&self) -> WifipllDlCtrl6R {
        WifipllDlCtrl6R::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn wifipll_dl_ctrl_5(&self) -> WifipllDlCtrl5R {
        WifipllDlCtrl5R::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn wifipll_dl_ctrl_4(&self) -> WifipllDlCtrl4R {
        WifipllDlCtrl4R::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27"]
    #[inline(always)]
    pub fn wifipll_dl_ctrl_3_rf(&self) -> WifipllDlCtrl3RfR {
        WifipllDlCtrl3RfR::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn wifipll_dl_ctrl_3(&self) -> WifipllDlCtrl3R {
        WifipllDlCtrl3R::new(((self.bits >> 28) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:15"]
    #[inline(always)]
    pub fn wifipll_resv(&mut self) -> WifipllResvW<'_, WifiPllCfg14Spec> {
        WifipllResvW::new(self, 0)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn sscdiv_dl_ctrl(&mut self) -> SscdivDlCtrlW<'_, WifiPllCfg14Spec> {
        SscdivDlCtrlW::new(self, 16)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn usbpll_dl_ctrl(&mut self) -> UsbpllDlCtrlW<'_, WifiPllCfg14Spec> {
        UsbpllDlCtrlW::new(self, 17)
    }
    #[doc = "Bit 18"]
    #[inline(always)]
    pub fn wifipll_dl_ctrl_30(&mut self) -> WifipllDlCtrl30W<'_, WifiPllCfg14Spec> {
        WifipllDlCtrl30W::new(self, 18)
    }
    #[doc = "Bit 19"]
    #[inline(always)]
    pub fn wifipll_dl_ctrl_20(&mut self) -> WifipllDlCtrl20W<'_, WifiPllCfg14Spec> {
        WifipllDlCtrl20W::new(self, 19)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn wifipll_dl_ctrl_12(&mut self) -> WifipllDlCtrl12W<'_, WifiPllCfg14Spec> {
        WifipllDlCtrl12W::new(self, 20)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn wifipll_dl_ctrl_10(&mut self) -> WifipllDlCtrl10W<'_, WifiPllCfg14Spec> {
        WifipllDlCtrl10W::new(self, 21)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn wifipll_dl_ctrl_8(&mut self) -> WifipllDlCtrl8W<'_, WifiPllCfg14Spec> {
        WifipllDlCtrl8W::new(self, 22)
    }
    #[doc = "Bit 23"]
    #[inline(always)]
    pub fn wifipll_dl_ctrl_6_rf(&mut self) -> WifipllDlCtrl6RfW<'_, WifiPllCfg14Spec> {
        WifipllDlCtrl6RfW::new(self, 23)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn wifipll_dl_ctrl_6(&mut self) -> WifipllDlCtrl6W<'_, WifiPllCfg14Spec> {
        WifipllDlCtrl6W::new(self, 24)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn wifipll_dl_ctrl_5(&mut self) -> WifipllDlCtrl5W<'_, WifiPllCfg14Spec> {
        WifipllDlCtrl5W::new(self, 25)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn wifipll_dl_ctrl_4(&mut self) -> WifipllDlCtrl4W<'_, WifiPllCfg14Spec> {
        WifipllDlCtrl4W::new(self, 26)
    }
    #[doc = "Bit 27"]
    #[inline(always)]
    pub fn wifipll_dl_ctrl_3_rf(&mut self) -> WifipllDlCtrl3RfW<'_, WifiPllCfg14Spec> {
        WifipllDlCtrl3RfW::new(self, 27)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn wifipll_dl_ctrl_3(&mut self) -> WifipllDlCtrl3W<'_, WifiPllCfg14Spec> {
        WifipllDlCtrl3W::new(self, 28)
    }
}
#[doc = "wifi_pll_cfg14 register\n\nYou can [`read`](crate::Reg::read) this register and get [`wifi_pll_cfg14::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wifi_pll_cfg14::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct WifiPllCfg14Spec;
impl crate::RegisterSpec for WifiPllCfg14Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`wifi_pll_cfg14::R`](R) reader structure"]
impl crate::Readable for WifiPllCfg14Spec {}
#[doc = "`write(|w| ..)` method takes [`wifi_pll_cfg14::W`](W) writer structure"]
impl crate::Writable for WifiPllCfg14Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets wifi_pll_cfg14 to value 0xff00"]
impl crate::Resettable for WifiPllCfg14Spec {
    const RESET_VALUE: u32 = 0xff00;
}
