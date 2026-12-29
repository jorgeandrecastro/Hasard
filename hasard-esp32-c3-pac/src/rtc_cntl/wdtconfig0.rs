#[doc = "Register `WDTCONFIG0` reader"]
pub type R = crate::R<Wdtconfig0Spec>;
#[doc = "Register `WDTCONFIG0` writer"]
pub type W = crate::W<Wdtconfig0Spec>;
#[doc = "Field `WDT_CHIP_RESET_WIDTH` reader - chip reset siginal pulse width"]
pub type WdtChipResetWidthR = crate::FieldReader;
#[doc = "Field `WDT_CHIP_RESET_WIDTH` writer - chip reset siginal pulse width"]
pub type WdtChipResetWidthW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `WDT_CHIP_RESET_EN` reader - wdt reset whole chip enable"]
pub type WdtChipResetEnR = crate::BitReader;
#[doc = "Field `WDT_CHIP_RESET_EN` writer - wdt reset whole chip enable"]
pub type WdtChipResetEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `WDT_PAUSE_IN_SLP` reader - pause WDT in sleep"]
pub type WdtPauseInSlpR = crate::BitReader;
#[doc = "Field `WDT_PAUSE_IN_SLP` writer - pause WDT in sleep"]
pub type WdtPauseInSlpW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `WDT_APPCPU_RESET_EN` reader - enable WDT reset APP CPU"]
pub type WdtAppcpuResetEnR = crate::BitReader;
#[doc = "Field `WDT_APPCPU_RESET_EN` writer - enable WDT reset APP CPU"]
pub type WdtAppcpuResetEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `WDT_PROCPU_RESET_EN` reader - enable WDT reset PRO CPU"]
pub type WdtProcpuResetEnR = crate::BitReader;
#[doc = "Field `WDT_PROCPU_RESET_EN` writer - enable WDT reset PRO CPU"]
pub type WdtProcpuResetEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `WDT_FLASHBOOT_MOD_EN` reader - enable WDT in flash boot"]
pub type WdtFlashbootModEnR = crate::BitReader;
#[doc = "Field `WDT_FLASHBOOT_MOD_EN` writer - enable WDT in flash boot"]
pub type WdtFlashbootModEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `WDT_SYS_RESET_LENGTH` reader - system reset counter length"]
pub type WdtSysResetLengthR = crate::FieldReader;
#[doc = "Field `WDT_SYS_RESET_LENGTH` writer - system reset counter length"]
pub type WdtSysResetLengthW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `WDT_CPU_RESET_LENGTH` reader - CPU reset counter length"]
pub type WdtCpuResetLengthR = crate::FieldReader;
#[doc = "Field `WDT_CPU_RESET_LENGTH` writer - CPU reset counter length"]
pub type WdtCpuResetLengthW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `WDT_STG3` reader - 1: interrupt stage en"]
pub type WdtStg3R = crate::FieldReader;
#[doc = "Field `WDT_STG3` writer - 1: interrupt stage en"]
pub type WdtStg3W<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `WDT_STG2` reader - 1: interrupt stage en"]
pub type WdtStg2R = crate::FieldReader;
#[doc = "Field `WDT_STG2` writer - 1: interrupt stage en"]
pub type WdtStg2W<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `WDT_STG1` reader - 1: interrupt stage en"]
pub type WdtStg1R = crate::FieldReader;
#[doc = "Field `WDT_STG1` writer - 1: interrupt stage en"]
pub type WdtStg1W<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `WDT_STG0` reader - 1: interrupt stage en"]
pub type WdtStg0R = crate::FieldReader;
#[doc = "Field `WDT_STG0` writer - 1: interrupt stage en"]
pub type WdtStg0W<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `WDT_EN` reader - enable rtc wdt"]
pub type WdtEnR = crate::BitReader;
#[doc = "Field `WDT_EN` writer - enable rtc wdt"]
pub type WdtEnW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:7 - chip reset siginal pulse width"]
    #[inline(always)]
    pub fn wdt_chip_reset_width(&self) -> WdtChipResetWidthR {
        WdtChipResetWidthR::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bit 8 - wdt reset whole chip enable"]
    #[inline(always)]
    pub fn wdt_chip_reset_en(&self) -> WdtChipResetEnR {
        WdtChipResetEnR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - pause WDT in sleep"]
    #[inline(always)]
    pub fn wdt_pause_in_slp(&self) -> WdtPauseInSlpR {
        WdtPauseInSlpR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - enable WDT reset APP CPU"]
    #[inline(always)]
    pub fn wdt_appcpu_reset_en(&self) -> WdtAppcpuResetEnR {
        WdtAppcpuResetEnR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - enable WDT reset PRO CPU"]
    #[inline(always)]
    pub fn wdt_procpu_reset_en(&self) -> WdtProcpuResetEnR {
        WdtProcpuResetEnR::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - enable WDT in flash boot"]
    #[inline(always)]
    pub fn wdt_flashboot_mod_en(&self) -> WdtFlashbootModEnR {
        WdtFlashbootModEnR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bits 13:15 - system reset counter length"]
    #[inline(always)]
    pub fn wdt_sys_reset_length(&self) -> WdtSysResetLengthR {
        WdtSysResetLengthR::new(((self.bits >> 13) & 7) as u8)
    }
    #[doc = "Bits 16:18 - CPU reset counter length"]
    #[inline(always)]
    pub fn wdt_cpu_reset_length(&self) -> WdtCpuResetLengthR {
        WdtCpuResetLengthR::new(((self.bits >> 16) & 7) as u8)
    }
    #[doc = "Bits 19:21 - 1: interrupt stage en"]
    #[inline(always)]
    pub fn wdt_stg3(&self) -> WdtStg3R {
        WdtStg3R::new(((self.bits >> 19) & 7) as u8)
    }
    #[doc = "Bits 22:24 - 1: interrupt stage en"]
    #[inline(always)]
    pub fn wdt_stg2(&self) -> WdtStg2R {
        WdtStg2R::new(((self.bits >> 22) & 7) as u8)
    }
    #[doc = "Bits 25:27 - 1: interrupt stage en"]
    #[inline(always)]
    pub fn wdt_stg1(&self) -> WdtStg1R {
        WdtStg1R::new(((self.bits >> 25) & 7) as u8)
    }
    #[doc = "Bits 28:30 - 1: interrupt stage en"]
    #[inline(always)]
    pub fn wdt_stg0(&self) -> WdtStg0R {
        WdtStg0R::new(((self.bits >> 28) & 7) as u8)
    }
    #[doc = "Bit 31 - enable rtc wdt"]
    #[inline(always)]
    pub fn wdt_en(&self) -> WdtEnR {
        WdtEnR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:7 - chip reset siginal pulse width"]
    #[inline(always)]
    pub fn wdt_chip_reset_width(&mut self) -> WdtChipResetWidthW<'_, Wdtconfig0Spec> {
        WdtChipResetWidthW::new(self, 0)
    }
    #[doc = "Bit 8 - wdt reset whole chip enable"]
    #[inline(always)]
    pub fn wdt_chip_reset_en(&mut self) -> WdtChipResetEnW<'_, Wdtconfig0Spec> {
        WdtChipResetEnW::new(self, 8)
    }
    #[doc = "Bit 9 - pause WDT in sleep"]
    #[inline(always)]
    pub fn wdt_pause_in_slp(&mut self) -> WdtPauseInSlpW<'_, Wdtconfig0Spec> {
        WdtPauseInSlpW::new(self, 9)
    }
    #[doc = "Bit 10 - enable WDT reset APP CPU"]
    #[inline(always)]
    pub fn wdt_appcpu_reset_en(&mut self) -> WdtAppcpuResetEnW<'_, Wdtconfig0Spec> {
        WdtAppcpuResetEnW::new(self, 10)
    }
    #[doc = "Bit 11 - enable WDT reset PRO CPU"]
    #[inline(always)]
    pub fn wdt_procpu_reset_en(&mut self) -> WdtProcpuResetEnW<'_, Wdtconfig0Spec> {
        WdtProcpuResetEnW::new(self, 11)
    }
    #[doc = "Bit 12 - enable WDT in flash boot"]
    #[inline(always)]
    pub fn wdt_flashboot_mod_en(&mut self) -> WdtFlashbootModEnW<'_, Wdtconfig0Spec> {
        WdtFlashbootModEnW::new(self, 12)
    }
    #[doc = "Bits 13:15 - system reset counter length"]
    #[inline(always)]
    pub fn wdt_sys_reset_length(&mut self) -> WdtSysResetLengthW<'_, Wdtconfig0Spec> {
        WdtSysResetLengthW::new(self, 13)
    }
    #[doc = "Bits 16:18 - CPU reset counter length"]
    #[inline(always)]
    pub fn wdt_cpu_reset_length(&mut self) -> WdtCpuResetLengthW<'_, Wdtconfig0Spec> {
        WdtCpuResetLengthW::new(self, 16)
    }
    #[doc = "Bits 19:21 - 1: interrupt stage en"]
    #[inline(always)]
    pub fn wdt_stg3(&mut self) -> WdtStg3W<'_, Wdtconfig0Spec> {
        WdtStg3W::new(self, 19)
    }
    #[doc = "Bits 22:24 - 1: interrupt stage en"]
    #[inline(always)]
    pub fn wdt_stg2(&mut self) -> WdtStg2W<'_, Wdtconfig0Spec> {
        WdtStg2W::new(self, 22)
    }
    #[doc = "Bits 25:27 - 1: interrupt stage en"]
    #[inline(always)]
    pub fn wdt_stg1(&mut self) -> WdtStg1W<'_, Wdtconfig0Spec> {
        WdtStg1W::new(self, 25)
    }
    #[doc = "Bits 28:30 - 1: interrupt stage en"]
    #[inline(always)]
    pub fn wdt_stg0(&mut self) -> WdtStg0W<'_, Wdtconfig0Spec> {
        WdtStg0W::new(self, 28)
    }
    #[doc = "Bit 31 - enable rtc wdt"]
    #[inline(always)]
    pub fn wdt_en(&mut self) -> WdtEnW<'_, Wdtconfig0Spec> {
        WdtEnW::new(self, 31)
    }
}
#[doc = "rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`wdtconfig0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wdtconfig0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Wdtconfig0Spec;
impl crate::RegisterSpec for Wdtconfig0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`wdtconfig0::R`](R) reader structure"]
impl crate::Readable for Wdtconfig0Spec {}
#[doc = "`write(|w| ..)` method takes [`wdtconfig0::W`](W) writer structure"]
impl crate::Writable for Wdtconfig0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets WDTCONFIG0 to value 0x0001_3214"]
impl crate::Resettable for Wdtconfig0Spec {
    const RESET_VALUE: u32 = 0x0001_3214;
}
