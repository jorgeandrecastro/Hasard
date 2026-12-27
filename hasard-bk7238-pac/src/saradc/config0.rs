#[doc = "Register `config0` reader"]
pub type R = crate::R<Config0Spec>;
#[doc = "Register `config0` writer"]
pub type W = crate::W<Config0Spec>;
#[doc = "Field `saradc_adc_start_sadc` reader - "]
pub type SaradcAdcStartSadcR = crate::BitReader;
#[doc = "Field `saradc_adc_start_sadc` writer - "]
pub type SaradcAdcStartSadcW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `saradc_adc_force_quit` reader - "]
pub type SaradcAdcForceQuitR = crate::BitReader;
#[doc = "Field `saradc_adc_force_quit` writer - "]
pub type SaradcAdcForceQuitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `saradc_adc_pwr_xus` reader - "]
pub type SaradcAdcPwrXusR = crate::FieldReader<u16>;
#[doc = "Field `saradc_adc_pwr_xus` writer - "]
pub type SaradcAdcPwrXusW<'a, REG> = crate::FieldWriter<'a, REG, 11, u16>;
#[doc = "Field `saradc_adc_xtal_freq` reader - "]
pub type SaradcAdcXtalFreqR = crate::FieldReader;
#[doc = "Field `saradc_adc_xtal_freq` writer - "]
pub type SaradcAdcXtalFreqW<'a, REG> = crate::FieldWriter<'a, REG, 7>;
#[doc = "Field `saradc_adc_nt_num` reader - "]
pub type SaradcAdcNtNumR = crate::FieldReader;
#[doc = "Field `saradc_adc_nt_num` writer - "]
pub type SaradcAdcNtNumW<'a, REG> = crate::FieldWriter<'a, REG, 7>;
#[doc = "Field `saradc_adc_clk` reader - "]
pub type SaradcAdcClkR = crate::BitReader;
#[doc = "Field `saradc_adc_clk` writer - "]
pub type SaradcAdcClkW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `saradc_adc_pwd` reader - "]
pub type SaradcAdcPwdR = crate::BitReader;
#[doc = "Field `saradc_adc_pwd` writer - "]
pub type SaradcAdcPwdW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn saradc_adc_start_sadc(&self) -> SaradcAdcStartSadcR {
        SaradcAdcStartSadcR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn saradc_adc_force_quit(&self) -> SaradcAdcForceQuitR {
        SaradcAdcForceQuitR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:12"]
    #[inline(always)]
    pub fn saradc_adc_pwr_xus(&self) -> SaradcAdcPwrXusR {
        SaradcAdcPwrXusR::new(((self.bits >> 2) & 0x07ff) as u16)
    }
    #[doc = "Bits 13:19"]
    #[inline(always)]
    pub fn saradc_adc_xtal_freq(&self) -> SaradcAdcXtalFreqR {
        SaradcAdcXtalFreqR::new(((self.bits >> 13) & 0x7f) as u8)
    }
    #[doc = "Bits 23:29"]
    #[inline(always)]
    pub fn saradc_adc_nt_num(&self) -> SaradcAdcNtNumR {
        SaradcAdcNtNumR::new(((self.bits >> 23) & 0x7f) as u8)
    }
    #[doc = "Bit 30"]
    #[inline(always)]
    pub fn saradc_adc_clk(&self) -> SaradcAdcClkR {
        SaradcAdcClkR::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn saradc_adc_pwd(&self) -> SaradcAdcPwdR {
        SaradcAdcPwdR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn saradc_adc_start_sadc(&mut self) -> SaradcAdcStartSadcW<'_, Config0Spec> {
        SaradcAdcStartSadcW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn saradc_adc_force_quit(&mut self) -> SaradcAdcForceQuitW<'_, Config0Spec> {
        SaradcAdcForceQuitW::new(self, 1)
    }
    #[doc = "Bits 2:12"]
    #[inline(always)]
    pub fn saradc_adc_pwr_xus(&mut self) -> SaradcAdcPwrXusW<'_, Config0Spec> {
        SaradcAdcPwrXusW::new(self, 2)
    }
    #[doc = "Bits 13:19"]
    #[inline(always)]
    pub fn saradc_adc_xtal_freq(&mut self) -> SaradcAdcXtalFreqW<'_, Config0Spec> {
        SaradcAdcXtalFreqW::new(self, 13)
    }
    #[doc = "Bits 23:29"]
    #[inline(always)]
    pub fn saradc_adc_nt_num(&mut self) -> SaradcAdcNtNumW<'_, Config0Spec> {
        SaradcAdcNtNumW::new(self, 23)
    }
    #[doc = "Bit 30"]
    #[inline(always)]
    pub fn saradc_adc_clk(&mut self) -> SaradcAdcClkW<'_, Config0Spec> {
        SaradcAdcClkW::new(self, 30)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn saradc_adc_pwd(&mut self) -> SaradcAdcPwdW<'_, Config0Spec> {
        SaradcAdcPwdW::new(self, 31)
    }
}
#[doc = "config0 register\n\nYou can [`read`](crate::Reg::read) this register and get [`config0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`config0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Config0Spec;
impl crate::RegisterSpec for Config0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`config0::R`](R) reader structure"]
impl crate::Readable for Config0Spec {}
#[doc = "`write(|w| ..)` method takes [`config0::W`](W) writer structure"]
impl crate::Writable for Config0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets config0 to value 0"]
impl crate::Resettable for Config0Spec {}
