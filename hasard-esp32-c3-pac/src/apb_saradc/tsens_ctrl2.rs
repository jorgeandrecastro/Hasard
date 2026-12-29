#[doc = "Register `TSENS_CTRL2` reader"]
pub type R = crate::R<TsensCtrl2Spec>;
#[doc = "Register `TSENS_CTRL2` writer"]
pub type W = crate::W<TsensCtrl2Spec>;
#[doc = "Field `TSENS_XPD_WAIT` reader - the time that power up tsens need wait"]
pub type TsensXpdWaitR = crate::FieldReader<u16>;
#[doc = "Field `TSENS_XPD_WAIT` writer - the time that power up tsens need wait"]
pub type TsensXpdWaitW<'a, REG> = crate::FieldWriter<'a, REG, 12, u16>;
#[doc = "Field `TSENS_XPD_FORCE` reader - force power up tsens"]
pub type TsensXpdForceR = crate::FieldReader;
#[doc = "Field `TSENS_XPD_FORCE` writer - force power up tsens"]
pub type TsensXpdForceW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `TSENS_CLK_INV` reader - inv tsens clk"]
pub type TsensClkInvR = crate::BitReader;
#[doc = "Field `TSENS_CLK_INV` writer - inv tsens clk"]
pub type TsensClkInvW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `TSENS_CLK_SEL` reader - tsens clk select"]
pub type TsensClkSelR = crate::BitReader;
#[doc = "Field `TSENS_CLK_SEL` writer - tsens clk select"]
pub type TsensClkSelW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:11 - the time that power up tsens need wait"]
    #[inline(always)]
    pub fn tsens_xpd_wait(&self) -> TsensXpdWaitR {
        TsensXpdWaitR::new((self.bits & 0x0fff) as u16)
    }
    #[doc = "Bits 12:13 - force power up tsens"]
    #[inline(always)]
    pub fn tsens_xpd_force(&self) -> TsensXpdForceR {
        TsensXpdForceR::new(((self.bits >> 12) & 3) as u8)
    }
    #[doc = "Bit 14 - inv tsens clk"]
    #[inline(always)]
    pub fn tsens_clk_inv(&self) -> TsensClkInvR {
        TsensClkInvR::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - tsens clk select"]
    #[inline(always)]
    pub fn tsens_clk_sel(&self) -> TsensClkSelR {
        TsensClkSelR::new(((self.bits >> 15) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:11 - the time that power up tsens need wait"]
    #[inline(always)]
    pub fn tsens_xpd_wait(&mut self) -> TsensXpdWaitW<'_, TsensCtrl2Spec> {
        TsensXpdWaitW::new(self, 0)
    }
    #[doc = "Bits 12:13 - force power up tsens"]
    #[inline(always)]
    pub fn tsens_xpd_force(&mut self) -> TsensXpdForceW<'_, TsensCtrl2Spec> {
        TsensXpdForceW::new(self, 12)
    }
    #[doc = "Bit 14 - inv tsens clk"]
    #[inline(always)]
    pub fn tsens_clk_inv(&mut self) -> TsensClkInvW<'_, TsensCtrl2Spec> {
        TsensClkInvW::new(self, 14)
    }
    #[doc = "Bit 15 - tsens clk select"]
    #[inline(always)]
    pub fn tsens_clk_sel(&mut self) -> TsensClkSelW<'_, TsensCtrl2Spec> {
        TsensClkSelW::new(self, 15)
    }
}
#[doc = "digital tsens configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`tsens_ctrl2::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tsens_ctrl2::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TsensCtrl2Spec;
impl crate::RegisterSpec for TsensCtrl2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`tsens_ctrl2::R`](R) reader structure"]
impl crate::Readable for TsensCtrl2Spec {}
#[doc = "`write(|w| ..)` method takes [`tsens_ctrl2::W`](W) writer structure"]
impl crate::Writable for TsensCtrl2Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets TSENS_CTRL2 to value 0x4002"]
impl crate::Resettable for TsensCtrl2Spec {
    const RESET_VALUE: u32 = 0x4002;
}
