#[doc = "Register `cgen_cfg3` reader"]
pub type R = crate::R<CgenCfg3Spec>;
#[doc = "Register `cgen_cfg3` writer"]
pub type W = crate::W<CgenCfg3Spec>;
#[doc = "Field `cgen_isp_wifipll_80m` reader - "]
pub type CgenIspWifipll80mR = crate::BitReader;
#[doc = "Field `cgen_isp_wifipll_80m` writer - "]
pub type CgenIspWifipll80mW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `cgen_isp_aupll_div5` reader - "]
pub type CgenIspAupllDiv5R = crate::BitReader;
#[doc = "Field `cgen_isp_aupll_div5` writer - "]
pub type CgenIspAupllDiv5W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `cgen_isp_aupll_div6` reader - "]
pub type CgenIspAupllDiv6R = crate::BitReader;
#[doc = "Field `cgen_isp_aupll_div6` writer - "]
pub type CgenIspAupllDiv6W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `cgen_top_aupll_div5` reader - "]
pub type CgenTopAupllDiv5R = crate::BitReader;
#[doc = "Field `cgen_top_aupll_div5` writer - "]
pub type CgenTopAupllDiv5W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `cgen_top_aupll_div6` reader - "]
pub type CgenTopAupllDiv6R = crate::BitReader;
#[doc = "Field `cgen_top_aupll_div6` writer - "]
pub type CgenTopAupllDiv6W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `cgen_psramb_wifipll_320m` reader - "]
pub type CgenPsrambWifipll320mR = crate::BitReader;
#[doc = "Field `cgen_psramb_wifipll_320m` writer - "]
pub type CgenPsrambWifipll320mW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `cgen_psramb_aupll_div1` reader - "]
pub type CgenPsrambAupllDiv1R = crate::BitReader;
#[doc = "Field `cgen_psramb_aupll_div1` writer - "]
pub type CgenPsrambAupllDiv1W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `cgen_top_wifipll_240m` reader - "]
pub type CgenTopWifipll240mR = crate::BitReader;
#[doc = "Field `cgen_top_wifipll_240m` writer - "]
pub type CgenTopWifipll240mW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `cgen_top_wifipll_320m` reader - "]
pub type CgenTopWifipll320mR = crate::BitReader;
#[doc = "Field `cgen_top_wifipll_320m` writer - "]
pub type CgenTopWifipll320mW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `cgen_top_aupll_div2` reader - "]
pub type CgenTopAupllDiv2R = crate::BitReader;
#[doc = "Field `cgen_top_aupll_div2` writer - "]
pub type CgenTopAupllDiv2W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `cgen_top_aupll_div1` reader - "]
pub type CgenTopAupllDiv1R = crate::BitReader;
#[doc = "Field `cgen_top_aupll_div1` writer - "]
pub type CgenTopAupllDiv1W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn cgen_isp_wifipll_80m(&self) -> CgenIspWifipll80mR {
        CgenIspWifipll80mR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn cgen_isp_aupll_div5(&self) -> CgenIspAupllDiv5R {
        CgenIspAupllDiv5R::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn cgen_isp_aupll_div6(&self) -> CgenIspAupllDiv6R {
        CgenIspAupllDiv6R::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn cgen_top_aupll_div5(&self) -> CgenTopAupllDiv5R {
        CgenTopAupllDiv5R::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn cgen_top_aupll_div6(&self) -> CgenTopAupllDiv6R {
        CgenTopAupllDiv6R::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn cgen_psramb_wifipll_320m(&self) -> CgenPsrambWifipll320mR {
        CgenPsrambWifipll320mR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn cgen_psramb_aupll_div1(&self) -> CgenPsrambAupllDiv1R {
        CgenPsrambAupllDiv1R::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn cgen_top_wifipll_240m(&self) -> CgenTopWifipll240mR {
        CgenTopWifipll240mR::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14"]
    #[inline(always)]
    pub fn cgen_top_wifipll_320m(&self) -> CgenTopWifipll320mR {
        CgenTopWifipll320mR::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn cgen_top_aupll_div2(&self) -> CgenTopAupllDiv2R {
        CgenTopAupllDiv2R::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn cgen_top_aupll_div1(&self) -> CgenTopAupllDiv1R {
        CgenTopAupllDiv1R::new(((self.bits >> 16) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn cgen_isp_wifipll_80m(&mut self) -> CgenIspWifipll80mW<'_, CgenCfg3Spec> {
        CgenIspWifipll80mW::new(self, 2)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn cgen_isp_aupll_div5(&mut self) -> CgenIspAupllDiv5W<'_, CgenCfg3Spec> {
        CgenIspAupllDiv5W::new(self, 3)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn cgen_isp_aupll_div6(&mut self) -> CgenIspAupllDiv6W<'_, CgenCfg3Spec> {
        CgenIspAupllDiv6W::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn cgen_top_aupll_div5(&mut self) -> CgenTopAupllDiv5W<'_, CgenCfg3Spec> {
        CgenTopAupllDiv5W::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn cgen_top_aupll_div6(&mut self) -> CgenTopAupllDiv6W<'_, CgenCfg3Spec> {
        CgenTopAupllDiv6W::new(self, 6)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn cgen_psramb_wifipll_320m(&mut self) -> CgenPsrambWifipll320mW<'_, CgenCfg3Spec> {
        CgenPsrambWifipll320mW::new(self, 7)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn cgen_psramb_aupll_div1(&mut self) -> CgenPsrambAupllDiv1W<'_, CgenCfg3Spec> {
        CgenPsrambAupllDiv1W::new(self, 8)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn cgen_top_wifipll_240m(&mut self) -> CgenTopWifipll240mW<'_, CgenCfg3Spec> {
        CgenTopWifipll240mW::new(self, 13)
    }
    #[doc = "Bit 14"]
    #[inline(always)]
    pub fn cgen_top_wifipll_320m(&mut self) -> CgenTopWifipll320mW<'_, CgenCfg3Spec> {
        CgenTopWifipll320mW::new(self, 14)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn cgen_top_aupll_div2(&mut self) -> CgenTopAupllDiv2W<'_, CgenCfg3Spec> {
        CgenTopAupllDiv2W::new(self, 15)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn cgen_top_aupll_div1(&mut self) -> CgenTopAupllDiv1W<'_, CgenCfg3Spec> {
        CgenTopAupllDiv1W::new(self, 16)
    }
}
#[doc = "cgen_cfg3 register\n\nYou can [`read`](crate::Reg::read) this register and get [`cgen_cfg3::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cgen_cfg3::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CgenCfg3Spec;
impl crate::RegisterSpec for CgenCfg3Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cgen_cfg3::R`](R) reader structure"]
impl crate::Readable for CgenCfg3Spec {}
#[doc = "`write(|w| ..)` method takes [`cgen_cfg3::W`](W) writer structure"]
impl crate::Writable for CgenCfg3Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets cgen_cfg3 to value 0x0001_e1fc"]
impl crate::Resettable for CgenCfg3Spec {
    const RESET_VALUE: u32 = 0x0001_e1fc;
}
