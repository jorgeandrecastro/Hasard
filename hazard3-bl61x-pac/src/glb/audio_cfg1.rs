#[doc = "Register `audio_cfg1` reader"]
pub type R = crate::R<AudioCfg1Spec>;
#[doc = "Register `audio_cfg1` writer"]
pub type W = crate::W<AudioCfg1Spec>;
#[doc = "Field `reg_audio_solo_clk_div` reader - "]
pub type RegAudioSoloClkDivR = crate::FieldReader;
#[doc = "Field `reg_audio_solo_clk_div` writer - "]
pub type RegAudioSoloClkDivW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `reg_audio_solo_clk_en` reader - "]
pub type RegAudioSoloClkEnR = crate::BitReader;
#[doc = "Field `reg_audio_solo_clk_en` writer - "]
pub type RegAudioSoloClkEnW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 16:23"]
    #[inline(always)]
    pub fn reg_audio_solo_clk_div(&self) -> RegAudioSoloClkDivR {
        RegAudioSoloClkDivR::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn reg_audio_solo_clk_en(&self) -> RegAudioSoloClkEnR {
        RegAudioSoloClkEnR::new(((self.bits >> 24) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 16:23"]
    #[inline(always)]
    pub fn reg_audio_solo_clk_div(&mut self) -> RegAudioSoloClkDivW<'_, AudioCfg1Spec> {
        RegAudioSoloClkDivW::new(self, 16)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn reg_audio_solo_clk_en(&mut self) -> RegAudioSoloClkEnW<'_, AudioCfg1Spec> {
        RegAudioSoloClkEnW::new(self, 24)
    }
}
#[doc = "audio_cfg1 register\n\nYou can [`read`](crate::Reg::read) this register and get [`audio_cfg1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`audio_cfg1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct AudioCfg1Spec;
impl crate::RegisterSpec for AudioCfg1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`audio_cfg1::R`](R) reader structure"]
impl crate::Readable for AudioCfg1Spec {}
#[doc = "`write(|w| ..)` method takes [`audio_cfg1::W`](W) writer structure"]
impl crate::Writable for AudioCfg1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets audio_cfg1 to value 0x0103_0000"]
impl crate::Resettable for AudioCfg1Spec {
    const RESET_VALUE: u32 = 0x0103_0000;
}
