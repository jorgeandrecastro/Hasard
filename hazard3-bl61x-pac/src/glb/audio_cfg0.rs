#[doc = "Register `audio_cfg0` reader"]
pub type R = crate::R<AudioCfg0Spec>;
#[doc = "Register `audio_cfg0` writer"]
pub type W = crate::W<AudioCfg0Spec>;
#[doc = "Field `reg_audio_adc_clk_div` reader - "]
pub type RegAudioAdcClkDivR = crate::FieldReader;
#[doc = "Field `reg_audio_adc_clk_div` writer - "]
pub type RegAudioAdcClkDivW<'a, REG> = crate::FieldWriter<'a, REG, 6>;
#[doc = "Field `reg_audio_adc_clk_en` reader - "]
pub type RegAudioAdcClkEnR = crate::BitReader;
#[doc = "Field `reg_audio_adc_clk_en` writer - "]
pub type RegAudioAdcClkEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_audio_auto_div_en` reader - "]
pub type RegAudioAutoDivEnR = crate::BitReader;
#[doc = "Field `reg_audio_auto_div_en` writer - "]
pub type RegAudioAutoDivEnW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 8:13"]
    #[inline(always)]
    pub fn reg_audio_adc_clk_div(&self) -> RegAudioAdcClkDivR {
        RegAudioAdcClkDivR::new(((self.bits >> 8) & 0x3f) as u8)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn reg_audio_adc_clk_en(&self) -> RegAudioAdcClkEnR {
        RegAudioAdcClkEnR::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn reg_audio_auto_div_en(&self) -> RegAudioAutoDivEnR {
        RegAudioAutoDivEnR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 8:13"]
    #[inline(always)]
    pub fn reg_audio_adc_clk_div(&mut self) -> RegAudioAdcClkDivW<'_, AudioCfg0Spec> {
        RegAudioAdcClkDivW::new(self, 8)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn reg_audio_adc_clk_en(&mut self) -> RegAudioAdcClkEnW<'_, AudioCfg0Spec> {
        RegAudioAdcClkEnW::new(self, 15)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn reg_audio_auto_div_en(&mut self) -> RegAudioAutoDivEnW<'_, AudioCfg0Spec> {
        RegAudioAutoDivEnW::new(self, 31)
    }
}
#[doc = "audio_cfg0 register\n\nYou can [`read`](crate::Reg::read) this register and get [`audio_cfg0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`audio_cfg0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct AudioCfg0Spec;
impl crate::RegisterSpec for AudioCfg0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`audio_cfg0::R`](R) reader structure"]
impl crate::Readable for AudioCfg0Spec {}
#[doc = "`write(|w| ..)` method takes [`audio_cfg0::W`](W) writer structure"]
impl crate::Writable for AudioCfg0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets audio_cfg0 to value 0x8000_8300"]
impl crate::Resettable for AudioCfg0Spec {
    const RESET_VALUE: u32 = 0x8000_8300;
}
