#[doc = "Register `BT_LPCK_DIV_FRAC` reader"]
pub type R = crate::R<BtLpckDivFracSpec>;
#[doc = "Register `BT_LPCK_DIV_FRAC` writer"]
pub type W = crate::W<BtLpckDivFracSpec>;
#[doc = "Field `BT_LPCK_DIV_B` reader - reg_bt_lpck_div_b"]
pub type BtLpckDivBR = crate::FieldReader<u16>;
#[doc = "Field `BT_LPCK_DIV_B` writer - reg_bt_lpck_div_b"]
pub type BtLpckDivBW<'a, REG> = crate::FieldWriter<'a, REG, 12, u16>;
#[doc = "Field `BT_LPCK_DIV_A` reader - reg_bt_lpck_div_a"]
pub type BtLpckDivAR = crate::FieldReader<u16>;
#[doc = "Field `BT_LPCK_DIV_A` writer - reg_bt_lpck_div_a"]
pub type BtLpckDivAW<'a, REG> = crate::FieldWriter<'a, REG, 12, u16>;
#[doc = "Field `LPCLK_SEL_RTC_SLOW` reader - reg_lpclk_sel_rtc_slow"]
pub type LpclkSelRtcSlowR = crate::BitReader;
#[doc = "Field `LPCLK_SEL_RTC_SLOW` writer - reg_lpclk_sel_rtc_slow"]
pub type LpclkSelRtcSlowW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `LPCLK_SEL_8M` reader - reg_lpclk_sel_8m"]
pub type LpclkSel8mR = crate::BitReader;
#[doc = "Field `LPCLK_SEL_8M` writer - reg_lpclk_sel_8m"]
pub type LpclkSel8mW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `LPCLK_SEL_XTAL` reader - reg_lpclk_sel_xtal"]
pub type LpclkSelXtalR = crate::BitReader;
#[doc = "Field `LPCLK_SEL_XTAL` writer - reg_lpclk_sel_xtal"]
pub type LpclkSelXtalW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `LPCLK_SEL_XTAL32K` reader - reg_lpclk_sel_xtal32k"]
pub type LpclkSelXtal32kR = crate::BitReader;
#[doc = "Field `LPCLK_SEL_XTAL32K` writer - reg_lpclk_sel_xtal32k"]
pub type LpclkSelXtal32kW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `LPCLK_RTC_EN` reader - reg_lpclk_rtc_en"]
pub type LpclkRtcEnR = crate::BitReader;
#[doc = "Field `LPCLK_RTC_EN` writer - reg_lpclk_rtc_en"]
pub type LpclkRtcEnW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:11 - reg_bt_lpck_div_b"]
    #[inline(always)]
    pub fn bt_lpck_div_b(&self) -> BtLpckDivBR {
        BtLpckDivBR::new((self.bits & 0x0fff) as u16)
    }
    #[doc = "Bits 12:23 - reg_bt_lpck_div_a"]
    #[inline(always)]
    pub fn bt_lpck_div_a(&self) -> BtLpckDivAR {
        BtLpckDivAR::new(((self.bits >> 12) & 0x0fff) as u16)
    }
    #[doc = "Bit 24 - reg_lpclk_sel_rtc_slow"]
    #[inline(always)]
    pub fn lpclk_sel_rtc_slow(&self) -> LpclkSelRtcSlowR {
        LpclkSelRtcSlowR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - reg_lpclk_sel_8m"]
    #[inline(always)]
    pub fn lpclk_sel_8m(&self) -> LpclkSel8mR {
        LpclkSel8mR::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - reg_lpclk_sel_xtal"]
    #[inline(always)]
    pub fn lpclk_sel_xtal(&self) -> LpclkSelXtalR {
        LpclkSelXtalR::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - reg_lpclk_sel_xtal32k"]
    #[inline(always)]
    pub fn lpclk_sel_xtal32k(&self) -> LpclkSelXtal32kR {
        LpclkSelXtal32kR::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - reg_lpclk_rtc_en"]
    #[inline(always)]
    pub fn lpclk_rtc_en(&self) -> LpclkRtcEnR {
        LpclkRtcEnR::new(((self.bits >> 28) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:11 - reg_bt_lpck_div_b"]
    #[inline(always)]
    pub fn bt_lpck_div_b(&mut self) -> BtLpckDivBW<'_, BtLpckDivFracSpec> {
        BtLpckDivBW::new(self, 0)
    }
    #[doc = "Bits 12:23 - reg_bt_lpck_div_a"]
    #[inline(always)]
    pub fn bt_lpck_div_a(&mut self) -> BtLpckDivAW<'_, BtLpckDivFracSpec> {
        BtLpckDivAW::new(self, 12)
    }
    #[doc = "Bit 24 - reg_lpclk_sel_rtc_slow"]
    #[inline(always)]
    pub fn lpclk_sel_rtc_slow(&mut self) -> LpclkSelRtcSlowW<'_, BtLpckDivFracSpec> {
        LpclkSelRtcSlowW::new(self, 24)
    }
    #[doc = "Bit 25 - reg_lpclk_sel_8m"]
    #[inline(always)]
    pub fn lpclk_sel_8m(&mut self) -> LpclkSel8mW<'_, BtLpckDivFracSpec> {
        LpclkSel8mW::new(self, 25)
    }
    #[doc = "Bit 26 - reg_lpclk_sel_xtal"]
    #[inline(always)]
    pub fn lpclk_sel_xtal(&mut self) -> LpclkSelXtalW<'_, BtLpckDivFracSpec> {
        LpclkSelXtalW::new(self, 26)
    }
    #[doc = "Bit 27 - reg_lpclk_sel_xtal32k"]
    #[inline(always)]
    pub fn lpclk_sel_xtal32k(&mut self) -> LpclkSelXtal32kW<'_, BtLpckDivFracSpec> {
        LpclkSelXtal32kW::new(self, 27)
    }
    #[doc = "Bit 28 - reg_lpclk_rtc_en"]
    #[inline(always)]
    pub fn lpclk_rtc_en(&mut self) -> LpclkRtcEnW<'_, BtLpckDivFracSpec> {
        LpclkRtcEnW::new(self, 28)
    }
}
#[doc = "clock config register\n\nYou can [`read`](crate::Reg::read) this register and get [`bt_lpck_div_frac::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bt_lpck_div_frac::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct BtLpckDivFracSpec;
impl crate::RegisterSpec for BtLpckDivFracSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`bt_lpck_div_frac::R`](R) reader structure"]
impl crate::Readable for BtLpckDivFracSpec {}
#[doc = "`write(|w| ..)` method takes [`bt_lpck_div_frac::W`](W) writer structure"]
impl crate::Writable for BtLpckDivFracSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets BT_LPCK_DIV_FRAC to value 0x0200_1001"]
impl crate::Resettable for BtLpckDivFracSpec {
    const RESET_VALUE: u32 = 0x0200_1001;
}
