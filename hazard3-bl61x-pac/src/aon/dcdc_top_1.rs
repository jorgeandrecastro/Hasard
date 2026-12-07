#[doc = "Register `dcdc_top_1` reader"]
pub type R = crate::R<DcdcTop1Spec>;
#[doc = "Register `dcdc_top_1` writer"]
pub type W = crate::W<DcdcTop1Spec>;
#[doc = "Field `dcdc_force_en_cs_zvs_aon` reader - "]
pub type DcdcForceEnCsZvsAonR = crate::BitReader;
#[doc = "Field `dcdc_force_en_cs_zvs_aon` writer - "]
pub type DcdcForceEnCsZvsAonW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `dcdc_cs_delay_aon` reader - "]
pub type DcdcCsDelayAonR = crate::FieldReader;
#[doc = "Field `dcdc_cs_delay_aon` writer - "]
pub type DcdcCsDelayAonW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `dcdc_zvs_td_opt_aon` reader - "]
pub type DcdcZvsTdOptAonR = crate::FieldReader;
#[doc = "Field `dcdc_zvs_td_opt_aon` writer - "]
pub type DcdcZvsTdOptAonW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `dcdc_nonoverlap_td_aon` reader - "]
pub type DcdcNonoverlapTdAonR = crate::FieldReader;
#[doc = "Field `dcdc_nonoverlap_td_aon` writer - "]
pub type DcdcNonoverlapTdAonW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Field `dcdc_rc_sel_aon` reader - "]
pub type DcdcRcSelAonR = crate::FieldReader;
#[doc = "Field `dcdc_rc_sel_aon` writer - "]
pub type DcdcRcSelAonW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `dcdc_chf_sel_aon` reader - "]
pub type DcdcChfSelAonR = crate::FieldReader;
#[doc = "Field `dcdc_chf_sel_aon` writer - "]
pub type DcdcChfSelAonW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `dcdc_cfb_sel_aon` reader - "]
pub type DcdcCfbSelAonR = crate::FieldReader;
#[doc = "Field `dcdc_cfb_sel_aon` writer - "]
pub type DcdcCfbSelAonW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `dcdc_en_antiring_aon` reader - "]
pub type DcdcEnAntiringAonR = crate::BitReader;
#[doc = "Field `dcdc_en_antiring_aon` writer - "]
pub type DcdcEnAntiringAonW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `dcdc_pulldown_aon` reader - "]
pub type DcdcPulldownAonR = crate::BitReader;
#[doc = "Field `dcdc_pulldown_aon` writer - "]
pub type DcdcPulldownAonW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn dcdc_force_en_cs_zvs_aon(&self) -> DcdcForceEnCsZvsAonR {
        DcdcForceEnCsZvsAonR::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:3"]
    #[inline(always)]
    pub fn dcdc_cs_delay_aon(&self) -> DcdcCsDelayAonR {
        DcdcCsDelayAonR::new(((self.bits >> 1) & 7) as u8)
    }
    #[doc = "Bits 4:6"]
    #[inline(always)]
    pub fn dcdc_zvs_td_opt_aon(&self) -> DcdcZvsTdOptAonR {
        DcdcZvsTdOptAonR::new(((self.bits >> 4) & 7) as u8)
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn dcdc_nonoverlap_td_aon(&self) -> DcdcNonoverlapTdAonR {
        DcdcNonoverlapTdAonR::new(((self.bits >> 8) & 0x1f) as u8)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn dcdc_rc_sel_aon(&self) -> DcdcRcSelAonR {
        DcdcRcSelAonR::new(((self.bits >> 16) & 0x0f) as u8)
    }
    #[doc = "Bits 20:23"]
    #[inline(always)]
    pub fn dcdc_chf_sel_aon(&self) -> DcdcChfSelAonR {
        DcdcChfSelAonR::new(((self.bits >> 20) & 0x0f) as u8)
    }
    #[doc = "Bits 24:27"]
    #[inline(always)]
    pub fn dcdc_cfb_sel_aon(&self) -> DcdcCfbSelAonR {
        DcdcCfbSelAonR::new(((self.bits >> 24) & 0x0f) as u8)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn dcdc_en_antiring_aon(&self) -> DcdcEnAntiringAonR {
        DcdcEnAntiringAonR::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29"]
    #[inline(always)]
    pub fn dcdc_pulldown_aon(&self) -> DcdcPulldownAonR {
        DcdcPulldownAonR::new(((self.bits >> 29) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn dcdc_force_en_cs_zvs_aon(&mut self) -> DcdcForceEnCsZvsAonW<'_, DcdcTop1Spec> {
        DcdcForceEnCsZvsAonW::new(self, 0)
    }
    #[doc = "Bits 1:3"]
    #[inline(always)]
    pub fn dcdc_cs_delay_aon(&mut self) -> DcdcCsDelayAonW<'_, DcdcTop1Spec> {
        DcdcCsDelayAonW::new(self, 1)
    }
    #[doc = "Bits 4:6"]
    #[inline(always)]
    pub fn dcdc_zvs_td_opt_aon(&mut self) -> DcdcZvsTdOptAonW<'_, DcdcTop1Spec> {
        DcdcZvsTdOptAonW::new(self, 4)
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn dcdc_nonoverlap_td_aon(&mut self) -> DcdcNonoverlapTdAonW<'_, DcdcTop1Spec> {
        DcdcNonoverlapTdAonW::new(self, 8)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn dcdc_rc_sel_aon(&mut self) -> DcdcRcSelAonW<'_, DcdcTop1Spec> {
        DcdcRcSelAonW::new(self, 16)
    }
    #[doc = "Bits 20:23"]
    #[inline(always)]
    pub fn dcdc_chf_sel_aon(&mut self) -> DcdcChfSelAonW<'_, DcdcTop1Spec> {
        DcdcChfSelAonW::new(self, 20)
    }
    #[doc = "Bits 24:27"]
    #[inline(always)]
    pub fn dcdc_cfb_sel_aon(&mut self) -> DcdcCfbSelAonW<'_, DcdcTop1Spec> {
        DcdcCfbSelAonW::new(self, 24)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn dcdc_en_antiring_aon(&mut self) -> DcdcEnAntiringAonW<'_, DcdcTop1Spec> {
        DcdcEnAntiringAonW::new(self, 28)
    }
    #[doc = "Bit 29"]
    #[inline(always)]
    pub fn dcdc_pulldown_aon(&mut self) -> DcdcPulldownAonW<'_, DcdcTop1Spec> {
        DcdcPulldownAonW::new(self, 29)
    }
}
#[doc = "dcdc_top_1 register\n\nYou can [`read`](crate::Reg::read) this register and get [`dcdc_top_1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dcdc_top_1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DcdcTop1Spec;
impl crate::RegisterSpec for DcdcTop1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dcdc_top_1::R`](R) reader structure"]
impl crate::Readable for DcdcTop1Spec {}
#[doc = "`write(|w| ..)` method takes [`dcdc_top_1::W`](W) writer structure"]
impl crate::Writable for DcdcTop1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets dcdc_top_1 to value 0x1818_0048"]
impl crate::Resettable for DcdcTop1Spec {
    const RESET_VALUE: u32 = 0x1818_0048;
}
