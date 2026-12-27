#[doc = "Register `gpio_14_config` reader"]
pub type R = crate::R<Gpio14ConfigSpec>;
#[doc = "Register `gpio_14_config` writer"]
pub type W = crate::W<Gpio14ConfigSpec>;
#[doc = "Field `gcfg_input_bit` reader - "]
pub type GcfgInputBitR = crate::BitReader;
#[doc = "Field `gcfg_input_bit` writer - "]
pub type GcfgInputBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `gcfg_output_bit` reader - "]
pub type GcfgOutputBitR = crate::BitReader;
#[doc = "Field `gcfg_output_bit` writer - "]
pub type GcfgOutputBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `gcfg_input_enable_bit` reader - "]
pub type GcfgInputEnableBitR = crate::BitReader;
#[doc = "Field `gcfg_input_enable_bit` writer - "]
pub type GcfgInputEnableBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `gcfg_output_enable_bit` reader - "]
pub type GcfgOutputEnableBitR = crate::BitReader;
#[doc = "Field `gcfg_output_enable_bit` writer - "]
pub type GcfgOutputEnableBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `gcfg_pull_mode_bit` reader - "]
pub type GcfgPullModeBitR = crate::BitReader;
#[doc = "Field `gcfg_pull_mode_bit` writer - "]
pub type GcfgPullModeBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `gcfg_pull_enable_bit` reader - "]
pub type GcfgPullEnableBitR = crate::BitReader;
#[doc = "Field `gcfg_pull_enable_bit` writer - "]
pub type GcfgPullEnableBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `gcfg_function_enable_bit` reader - "]
pub type GcfgFunctionEnableBitR = crate::BitReader;
#[doc = "Field `gcfg_function_enable_bit` writer - "]
pub type GcfgFunctionEnableBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `gcfg_input_monitor_bit` reader - "]
pub type GcfgInputMonitorBitR = crate::BitReader;
#[doc = "Field `gcfg_input_monitor_bit` writer - "]
pub type GcfgInputMonitorBitW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn gcfg_input_bit(&self) -> GcfgInputBitR {
        GcfgInputBitR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn gcfg_output_bit(&self) -> GcfgOutputBitR {
        GcfgOutputBitR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn gcfg_input_enable_bit(&self) -> GcfgInputEnableBitR {
        GcfgInputEnableBitR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn gcfg_output_enable_bit(&self) -> GcfgOutputEnableBitR {
        GcfgOutputEnableBitR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn gcfg_pull_mode_bit(&self) -> GcfgPullModeBitR {
        GcfgPullModeBitR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn gcfg_pull_enable_bit(&self) -> GcfgPullEnableBitR {
        GcfgPullEnableBitR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn gcfg_function_enable_bit(&self) -> GcfgFunctionEnableBitR {
        GcfgFunctionEnableBitR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn gcfg_input_monitor_bit(&self) -> GcfgInputMonitorBitR {
        GcfgInputMonitorBitR::new(((self.bits >> 7) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn gcfg_input_bit(&mut self) -> GcfgInputBitW<'_, Gpio14ConfigSpec> {
        GcfgInputBitW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn gcfg_output_bit(&mut self) -> GcfgOutputBitW<'_, Gpio14ConfigSpec> {
        GcfgOutputBitW::new(self, 1)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn gcfg_input_enable_bit(&mut self) -> GcfgInputEnableBitW<'_, Gpio14ConfigSpec> {
        GcfgInputEnableBitW::new(self, 2)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn gcfg_output_enable_bit(&mut self) -> GcfgOutputEnableBitW<'_, Gpio14ConfigSpec> {
        GcfgOutputEnableBitW::new(self, 3)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn gcfg_pull_mode_bit(&mut self) -> GcfgPullModeBitW<'_, Gpio14ConfigSpec> {
        GcfgPullModeBitW::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn gcfg_pull_enable_bit(&mut self) -> GcfgPullEnableBitW<'_, Gpio14ConfigSpec> {
        GcfgPullEnableBitW::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn gcfg_function_enable_bit(&mut self) -> GcfgFunctionEnableBitW<'_, Gpio14ConfigSpec> {
        GcfgFunctionEnableBitW::new(self, 6)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn gcfg_input_monitor_bit(&mut self) -> GcfgInputMonitorBitW<'_, Gpio14ConfigSpec> {
        GcfgInputMonitorBitW::new(self, 7)
    }
}
#[doc = "gpio_14_config register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_14_config::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_14_config::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Gpio14ConfigSpec;
impl crate::RegisterSpec for Gpio14ConfigSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpio_14_config::R`](R) reader structure"]
impl crate::Readable for Gpio14ConfigSpec {}
#[doc = "`write(|w| ..)` method takes [`gpio_14_config::W`](W) writer structure"]
impl crate::Writable for Gpio14ConfigSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpio_14_config to value 0"]
impl crate::Resettable for Gpio14ConfigSpec {}
