#[doc = "Register `block_en_cfg` reader"]
pub type R = crate::R<BlockEnCfgSpec>;
#[doc = "Register `block_en_cfg` writer"]
pub type W = crate::W<BlockEnCfgSpec>;
#[doc = "Field `blk_en_flash` reader - "]
pub type BlkEnFlashR = crate::BitReader;
#[doc = "Field `blk_en_flash` writer - "]
pub type BlkEnFlashW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `blk_en_analog_sys_ldo` reader - "]
pub type BlkEnAnalogSysLdoR = crate::BitReader;
#[doc = "Field `blk_en_analog_sys_ldo` writer - "]
pub type BlkEnAnalogSysLdoW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `blk_en_xtal2rf` reader - "]
pub type BlkEnXtal2rfR = crate::BitReader;
#[doc = "Field `blk_en_xtal2rf` writer - "]
pub type BlkEnXtal2rfW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `blk_en_26m_xtal_low_power` reader - "]
pub type BlkEn26mXtalLowPowerR = crate::BitReader;
#[doc = "Field `blk_en_26m_xtal_low_power` writer - "]
pub type BlkEn26mXtalLowPowerW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `blk_en_temprature_sensor` reader - "]
pub type BlkEnTempratureSensorR = crate::BitReader;
#[doc = "Field `blk_en_temprature_sensor` writer - "]
pub type BlkEnTempratureSensorW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `blk_en_saradc` reader - "]
pub type BlkEnSaradcR = crate::BitReader;
#[doc = "Field `blk_en_saradc` writer - "]
pub type BlkEnSaradcW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `blk_en_audio_random_generator` reader - "]
pub type BlkEnAudioRandomGeneratorR = crate::BitReader;
#[doc = "Field `blk_en_audio_random_generator` writer - "]
pub type BlkEnAudioRandomGeneratorW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `blk_en_audio_pll` reader - "]
pub type BlkEnAudioPllR = crate::BitReader;
#[doc = "Field `blk_en_audio_pll` writer - "]
pub type BlkEnAudioPllW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `blk_en_mic_pga` reader - "]
pub type BlkEnMicPgaR = crate::BitReader;
#[doc = "Field `blk_en_mic_pga` writer - "]
pub type BlkEnMicPgaW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `blk_en_mic_qspi_ram_or_flash` reader - "]
pub type BlkEnMicQspiRamOrFlashR = crate::BitReader;
#[doc = "Field `blk_en_mic_qspi_ram_or_flash` writer - "]
pub type BlkEnMicQspiRamOrFlashW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `blk_en_nc` reader - "]
pub type BlkEnNcR = crate::BitReader;
#[doc = "Field `blk_en_nc` writer - "]
pub type BlkEnNcW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `block_en_word` reader - "]
pub type BlockEnWordR = crate::FieldReader<u16>;
#[doc = "Field `block_en_word` writer - "]
pub type BlockEnWordW<'a, REG> = crate::FieldWriter<'a, REG, 12, u16>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn blk_en_flash(&self) -> BlkEnFlashR {
        BlkEnFlashR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn blk_en_analog_sys_ldo(&self) -> BlkEnAnalogSysLdoR {
        BlkEnAnalogSysLdoR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn blk_en_xtal2rf(&self) -> BlkEnXtal2rfR {
        BlkEnXtal2rfR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn blk_en_26m_xtal_low_power(&self) -> BlkEn26mXtalLowPowerR {
        BlkEn26mXtalLowPowerR::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn blk_en_temprature_sensor(&self) -> BlkEnTempratureSensorR {
        BlkEnTempratureSensorR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn blk_en_saradc(&self) -> BlkEnSaradcR {
        BlkEnSaradcR::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn blk_en_audio_random_generator(&self) -> BlkEnAudioRandomGeneratorR {
        BlkEnAudioRandomGeneratorR::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn blk_en_audio_pll(&self) -> BlkEnAudioPllR {
        BlkEnAudioPllR::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn blk_en_mic_pga(&self) -> BlkEnMicPgaR {
        BlkEnMicPgaR::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18"]
    #[inline(always)]
    pub fn blk_en_mic_qspi_ram_or_flash(&self) -> BlkEnMicQspiRamOrFlashR {
        BlkEnMicQspiRamOrFlashR::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19"]
    #[inline(always)]
    pub fn blk_en_nc(&self) -> BlkEnNcR {
        BlkEnNcR::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bits 20:31"]
    #[inline(always)]
    pub fn block_en_word(&self) -> BlockEnWordR {
        BlockEnWordR::new(((self.bits >> 20) & 0x0fff) as u16)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn blk_en_flash(&mut self) -> BlkEnFlashW<'_, BlockEnCfgSpec> {
        BlkEnFlashW::new(self, 0)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn blk_en_analog_sys_ldo(&mut self) -> BlkEnAnalogSysLdoW<'_, BlockEnCfgSpec> {
        BlkEnAnalogSysLdoW::new(self, 8)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn blk_en_xtal2rf(&mut self) -> BlkEnXtal2rfW<'_, BlockEnCfgSpec> {
        BlkEnXtal2rfW::new(self, 10)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn blk_en_26m_xtal_low_power(&mut self) -> BlkEn26mXtalLowPowerW<'_, BlockEnCfgSpec> {
        BlkEn26mXtalLowPowerW::new(self, 11)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn blk_en_temprature_sensor(&mut self) -> BlkEnTempratureSensorW<'_, BlockEnCfgSpec> {
        BlkEnTempratureSensorW::new(self, 12)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn blk_en_saradc(&mut self) -> BlkEnSaradcW<'_, BlockEnCfgSpec> {
        BlkEnSaradcW::new(self, 13)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn blk_en_audio_random_generator(&mut self) -> BlkEnAudioRandomGeneratorW<'_, BlockEnCfgSpec> {
        BlkEnAudioRandomGeneratorW::new(self, 15)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn blk_en_audio_pll(&mut self) -> BlkEnAudioPllW<'_, BlockEnCfgSpec> {
        BlkEnAudioPllW::new(self, 16)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn blk_en_mic_pga(&mut self) -> BlkEnMicPgaW<'_, BlockEnCfgSpec> {
        BlkEnMicPgaW::new(self, 17)
    }
    #[doc = "Bit 18"]
    #[inline(always)]
    pub fn blk_en_mic_qspi_ram_or_flash(&mut self) -> BlkEnMicQspiRamOrFlashW<'_, BlockEnCfgSpec> {
        BlkEnMicQspiRamOrFlashW::new(self, 18)
    }
    #[doc = "Bit 19"]
    #[inline(always)]
    pub fn blk_en_nc(&mut self) -> BlkEnNcW<'_, BlockEnCfgSpec> {
        BlkEnNcW::new(self, 19)
    }
    #[doc = "Bits 20:31"]
    #[inline(always)]
    pub fn block_en_word(&mut self) -> BlockEnWordW<'_, BlockEnCfgSpec> {
        BlockEnWordW::new(self, 20)
    }
}
#[doc = "block_en_cfg register\n\nYou can [`read`](crate::Reg::read) this register and get [`block_en_cfg::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`block_en_cfg::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct BlockEnCfgSpec;
impl crate::RegisterSpec for BlockEnCfgSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`block_en_cfg::R`](R) reader structure"]
impl crate::Readable for BlockEnCfgSpec {}
#[doc = "`write(|w| ..)` method takes [`block_en_cfg::W`](W) writer structure"]
impl crate::Writable for BlockEnCfgSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets block_en_cfg to value 0"]
impl crate::Resettable for BlockEnCfgSpec {}
