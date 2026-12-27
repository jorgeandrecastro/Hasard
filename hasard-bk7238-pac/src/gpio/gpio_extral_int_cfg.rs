#[doc = "Register `gpio_extral_int_cfg` reader"]
pub type R = crate::R<GpioExtralIntCfgSpec>;
#[doc = "Register `gpio_extral_int_cfg` writer"]
pub type W = crate::W<GpioExtralIntCfgSpec>;
#[doc = "Field `dpll_unlock_int_en` reader - "]
pub type DpllUnlockIntEnR = crate::BitReader;
#[doc = "Field `dpll_unlock_int_en` writer - "]
pub type DpllUnlockIntEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `audio_dpll_unlock_int_en` reader - "]
pub type AudioDpllUnlockIntEnR = crate::BitReader;
#[doc = "Field `audio_dpll_unlock_int_en` writer - "]
pub type AudioDpllUnlockIntEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `dpll_unlock_int` reader - "]
pub type DpllUnlockIntR = crate::BitReader;
#[doc = "Field `dpll_unlock_int` writer - "]
pub type DpllUnlockIntW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `audio_dpll_unlock_int` reader - "]
pub type AudioDpllUnlockIntR = crate::BitReader;
#[doc = "Field `audio_dpll_unlock_int` writer - "]
pub type AudioDpllUnlockIntW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `i2c_io_sel_bit` reader - "]
pub type I2cIoSelBitR = crate::BitReader;
#[doc = "Field `i2c_io_sel_bit` writer - "]
pub type I2cIoSelBitW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn dpll_unlock_int_en(&self) -> DpllUnlockIntEnR {
        DpllUnlockIntEnR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn audio_dpll_unlock_int_en(&self) -> AudioDpllUnlockIntEnR {
        AudioDpllUnlockIntEnR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn dpll_unlock_int(&self) -> DpllUnlockIntR {
        DpllUnlockIntR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn audio_dpll_unlock_int(&self) -> AudioDpllUnlockIntR {
        AudioDpllUnlockIntR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn i2c_io_sel_bit(&self) -> I2cIoSelBitR {
        I2cIoSelBitR::new(((self.bits >> 8) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn dpll_unlock_int_en(&mut self) -> DpllUnlockIntEnW<'_, GpioExtralIntCfgSpec> {
        DpllUnlockIntEnW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn audio_dpll_unlock_int_en(&mut self) -> AudioDpllUnlockIntEnW<'_, GpioExtralIntCfgSpec> {
        AudioDpllUnlockIntEnW::new(self, 1)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn dpll_unlock_int(&mut self) -> DpllUnlockIntW<'_, GpioExtralIntCfgSpec> {
        DpllUnlockIntW::new(self, 2)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn audio_dpll_unlock_int(&mut self) -> AudioDpllUnlockIntW<'_, GpioExtralIntCfgSpec> {
        AudioDpllUnlockIntW::new(self, 3)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn i2c_io_sel_bit(&mut self) -> I2cIoSelBitW<'_, GpioExtralIntCfgSpec> {
        I2cIoSelBitW::new(self, 8)
    }
}
#[doc = "gpio_extral_int_cfg register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_extral_int_cfg::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_extral_int_cfg::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpioExtralIntCfgSpec;
impl crate::RegisterSpec for GpioExtralIntCfgSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpio_extral_int_cfg::R`](R) reader structure"]
impl crate::Readable for GpioExtralIntCfgSpec {}
#[doc = "`write(|w| ..)` method takes [`gpio_extral_int_cfg::W`](W) writer structure"]
impl crate::Writable for GpioExtralIntCfgSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpio_extral_int_cfg to value 0"]
impl crate::Resettable for GpioExtralIntCfgSpec {}
