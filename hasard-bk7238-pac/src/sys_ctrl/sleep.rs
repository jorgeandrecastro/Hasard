#[doc = "Register `sleep` reader"]
pub type R = crate::R<SleepSpec>;
#[doc = "Register `sleep` writer"]
pub type W = crate::W<SleepSpec>;
#[doc = "Field `sleep_mode` reader - "]
pub type SleepModeR = crate::FieldReader<u16>;
#[doc = "Field `sleep_mode` writer - "]
pub type SleepModeW<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
#[doc = "Field `rosc_pwd_deepsleep_bit` reader - "]
pub type RoscPwdDeepsleepBitR = crate::BitReader;
#[doc = "Field `rosc_pwd_deepsleep_bit` writer - "]
pub type RoscPwdDeepsleepBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `dco_pwd_sleep_bit` reader - "]
pub type DcoPwdSleepBitR = crate::BitReader;
#[doc = "Field `dco_pwd_sleep_bit` writer - "]
pub type DcoPwdSleepBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `flash_pwd_sleep_bit` reader - "]
pub type FlashPwdSleepBitR = crate::BitReader;
#[doc = "Field `flash_pwd_sleep_bit` writer - "]
pub type FlashPwdSleepBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `gpio_sleep_switch_bit` reader - "]
pub type GpioSleepSwitchBitR = crate::BitReader;
#[doc = "Field `gpio_sleep_switch_bit` writer - "]
pub type GpioSleepSwitchBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `procore_dly` reader - "]
pub type ProcoreDlyR = crate::FieldReader;
#[doc = "Field `procore_dly` writer - "]
pub type ProcoreDlyW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `boot_skip_bit` reader - "]
pub type BootSkipBitR = crate::BitReader;
#[doc = "Field `boot_skip_bit` writer - "]
pub type BootSkipBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `mem_ds_for_lvsleep_bit` reader - "]
pub type MemDsForLvsleepBitR = crate::BitReader;
#[doc = "Field `mem_ds_for_lvsleep_bit` writer - "]
pub type MemDsForLvsleepBitW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:15"]
    #[inline(always)]
    pub fn sleep_mode(&self) -> SleepModeR {
        SleepModeR::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn rosc_pwd_deepsleep_bit(&self) -> RoscPwdDeepsleepBitR {
        RoscPwdDeepsleepBitR::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn dco_pwd_sleep_bit(&self) -> DcoPwdSleepBitR {
        DcoPwdSleepBitR::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18"]
    #[inline(always)]
    pub fn flash_pwd_sleep_bit(&self) -> FlashPwdSleepBitR {
        FlashPwdSleepBitR::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19"]
    #[inline(always)]
    pub fn gpio_sleep_switch_bit(&self) -> GpioSleepSwitchBitR {
        GpioSleepSwitchBitR::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bits 20:23"]
    #[inline(always)]
    pub fn procore_dly(&self) -> ProcoreDlyR {
        ProcoreDlyR::new(((self.bits >> 20) & 0x0f) as u8)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn boot_skip_bit(&self) -> BootSkipBitR {
        BootSkipBitR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn mem_ds_for_lvsleep_bit(&self) -> MemDsForLvsleepBitR {
        MemDsForLvsleepBitR::new(((self.bits >> 25) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:15"]
    #[inline(always)]
    pub fn sleep_mode(&mut self) -> SleepModeW<'_, SleepSpec> {
        SleepModeW::new(self, 0)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn rosc_pwd_deepsleep_bit(&mut self) -> RoscPwdDeepsleepBitW<'_, SleepSpec> {
        RoscPwdDeepsleepBitW::new(self, 16)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn dco_pwd_sleep_bit(&mut self) -> DcoPwdSleepBitW<'_, SleepSpec> {
        DcoPwdSleepBitW::new(self, 17)
    }
    #[doc = "Bit 18"]
    #[inline(always)]
    pub fn flash_pwd_sleep_bit(&mut self) -> FlashPwdSleepBitW<'_, SleepSpec> {
        FlashPwdSleepBitW::new(self, 18)
    }
    #[doc = "Bit 19"]
    #[inline(always)]
    pub fn gpio_sleep_switch_bit(&mut self) -> GpioSleepSwitchBitW<'_, SleepSpec> {
        GpioSleepSwitchBitW::new(self, 19)
    }
    #[doc = "Bits 20:23"]
    #[inline(always)]
    pub fn procore_dly(&mut self) -> ProcoreDlyW<'_, SleepSpec> {
        ProcoreDlyW::new(self, 20)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn boot_skip_bit(&mut self) -> BootSkipBitW<'_, SleepSpec> {
        BootSkipBitW::new(self, 24)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn mem_ds_for_lvsleep_bit(&mut self) -> MemDsForLvsleepBitW<'_, SleepSpec> {
        MemDsForLvsleepBitW::new(self, 25)
    }
}
#[doc = "sleep register\n\nYou can [`read`](crate::Reg::read) this register and get [`sleep::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`sleep::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SleepSpec;
impl crate::RegisterSpec for SleepSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`sleep::R`](R) reader structure"]
impl crate::Readable for SleepSpec {}
#[doc = "`write(|w| ..)` method takes [`sleep::W`](W) writer structure"]
impl crate::Writable for SleepSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets sleep to value 0"]
impl crate::Resettable for SleepSpec {}
