#[doc = "Register `WDTCONFIG0` reader"]
pub type R = crate::R<Wdtconfig0Spec>;
#[doc = "Register `WDTCONFIG0` writer"]
pub type W = crate::W<Wdtconfig0Spec>;
#[doc = "Field `WDT_APPCPU_RESET_EN` reader - reg_wdt_appcpu_reset_en."]
pub type WdtAppcpuResetEnR = crate::BitReader;
#[doc = "Field `WDT_APPCPU_RESET_EN` writer - reg_wdt_appcpu_reset_en."]
pub type WdtAppcpuResetEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `WDT_PROCPU_RESET_EN` reader - reg_wdt_procpu_reset_en."]
pub type WdtProcpuResetEnR = crate::BitReader;
#[doc = "Field `WDT_PROCPU_RESET_EN` writer - reg_wdt_procpu_reset_en."]
pub type WdtProcpuResetEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `WDT_FLASHBOOT_MOD_EN` reader - reg_wdt_flashboot_mod_en."]
pub type WdtFlashbootModEnR = crate::BitReader;
#[doc = "Field `WDT_FLASHBOOT_MOD_EN` writer - reg_wdt_flashboot_mod_en."]
pub type WdtFlashbootModEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `WDT_SYS_RESET_LENGTH` reader - reg_wdt_sys_reset_length."]
pub type WdtSysResetLengthR = crate::FieldReader;
#[doc = "Field `WDT_SYS_RESET_LENGTH` writer - reg_wdt_sys_reset_length."]
pub type WdtSysResetLengthW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `WDT_CPU_RESET_LENGTH` reader - reg_wdt_cpu_reset_length."]
pub type WdtCpuResetLengthR = crate::FieldReader;
#[doc = "Field `WDT_CPU_RESET_LENGTH` writer - reg_wdt_cpu_reset_length."]
pub type WdtCpuResetLengthW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `WDT_USE_XTAL` reader - reg_wdt_use_xtal."]
pub type WdtUseXtalR = crate::BitReader;
#[doc = "Field `WDT_USE_XTAL` writer - reg_wdt_use_xtal."]
pub type WdtUseXtalW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `WDT_CONF_UPDATE_EN` writer - reg_wdt_conf_update_en."]
pub type WdtConfUpdateEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `WDT_STG3` reader - reg_wdt_stg3."]
pub type WdtStg3R = crate::FieldReader;
#[doc = "Field `WDT_STG3` writer - reg_wdt_stg3."]
pub type WdtStg3W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `WDT_STG2` reader - reg_wdt_stg2."]
pub type WdtStg2R = crate::FieldReader;
#[doc = "Field `WDT_STG2` writer - reg_wdt_stg2."]
pub type WdtStg2W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `WDT_STG1` reader - reg_wdt_stg1."]
pub type WdtStg1R = crate::FieldReader;
#[doc = "Field `WDT_STG1` writer - reg_wdt_stg1."]
pub type WdtStg1W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `WDT_STG0` reader - reg_wdt_stg0."]
pub type WdtStg0R = crate::FieldReader;
#[doc = "Field `WDT_STG0` writer - reg_wdt_stg0."]
pub type WdtStg0W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `WDT_EN` reader - reg_wdt_en."]
pub type WdtEnR = crate::BitReader;
#[doc = "Field `WDT_EN` writer - reg_wdt_en."]
pub type WdtEnW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 12 - reg_wdt_appcpu_reset_en."]
    #[inline(always)]
    pub fn wdt_appcpu_reset_en(&self) -> WdtAppcpuResetEnR {
        WdtAppcpuResetEnR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - reg_wdt_procpu_reset_en."]
    #[inline(always)]
    pub fn wdt_procpu_reset_en(&self) -> WdtProcpuResetEnR {
        WdtProcpuResetEnR::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - reg_wdt_flashboot_mod_en."]
    #[inline(always)]
    pub fn wdt_flashboot_mod_en(&self) -> WdtFlashbootModEnR {
        WdtFlashbootModEnR::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bits 15:17 - reg_wdt_sys_reset_length."]
    #[inline(always)]
    pub fn wdt_sys_reset_length(&self) -> WdtSysResetLengthR {
        WdtSysResetLengthR::new(((self.bits >> 15) & 7) as u8)
    }
    #[doc = "Bits 18:20 - reg_wdt_cpu_reset_length."]
    #[inline(always)]
    pub fn wdt_cpu_reset_length(&self) -> WdtCpuResetLengthR {
        WdtCpuResetLengthR::new(((self.bits >> 18) & 7) as u8)
    }
    #[doc = "Bit 21 - reg_wdt_use_xtal."]
    #[inline(always)]
    pub fn wdt_use_xtal(&self) -> WdtUseXtalR {
        WdtUseXtalR::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bits 23:24 - reg_wdt_stg3."]
    #[inline(always)]
    pub fn wdt_stg3(&self) -> WdtStg3R {
        WdtStg3R::new(((self.bits >> 23) & 3) as u8)
    }
    #[doc = "Bits 25:26 - reg_wdt_stg2."]
    #[inline(always)]
    pub fn wdt_stg2(&self) -> WdtStg2R {
        WdtStg2R::new(((self.bits >> 25) & 3) as u8)
    }
    #[doc = "Bits 27:28 - reg_wdt_stg1."]
    #[inline(always)]
    pub fn wdt_stg1(&self) -> WdtStg1R {
        WdtStg1R::new(((self.bits >> 27) & 3) as u8)
    }
    #[doc = "Bits 29:30 - reg_wdt_stg0."]
    #[inline(always)]
    pub fn wdt_stg0(&self) -> WdtStg0R {
        WdtStg0R::new(((self.bits >> 29) & 3) as u8)
    }
    #[doc = "Bit 31 - reg_wdt_en."]
    #[inline(always)]
    pub fn wdt_en(&self) -> WdtEnR {
        WdtEnR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 12 - reg_wdt_appcpu_reset_en."]
    #[inline(always)]
    pub fn wdt_appcpu_reset_en(&mut self) -> WdtAppcpuResetEnW<'_, Wdtconfig0Spec> {
        WdtAppcpuResetEnW::new(self, 12)
    }
    #[doc = "Bit 13 - reg_wdt_procpu_reset_en."]
    #[inline(always)]
    pub fn wdt_procpu_reset_en(&mut self) -> WdtProcpuResetEnW<'_, Wdtconfig0Spec> {
        WdtProcpuResetEnW::new(self, 13)
    }
    #[doc = "Bit 14 - reg_wdt_flashboot_mod_en."]
    #[inline(always)]
    pub fn wdt_flashboot_mod_en(&mut self) -> WdtFlashbootModEnW<'_, Wdtconfig0Spec> {
        WdtFlashbootModEnW::new(self, 14)
    }
    #[doc = "Bits 15:17 - reg_wdt_sys_reset_length."]
    #[inline(always)]
    pub fn wdt_sys_reset_length(&mut self) -> WdtSysResetLengthW<'_, Wdtconfig0Spec> {
        WdtSysResetLengthW::new(self, 15)
    }
    #[doc = "Bits 18:20 - reg_wdt_cpu_reset_length."]
    #[inline(always)]
    pub fn wdt_cpu_reset_length(&mut self) -> WdtCpuResetLengthW<'_, Wdtconfig0Spec> {
        WdtCpuResetLengthW::new(self, 18)
    }
    #[doc = "Bit 21 - reg_wdt_use_xtal."]
    #[inline(always)]
    pub fn wdt_use_xtal(&mut self) -> WdtUseXtalW<'_, Wdtconfig0Spec> {
        WdtUseXtalW::new(self, 21)
    }
    #[doc = "Bit 22 - reg_wdt_conf_update_en."]
    #[inline(always)]
    pub fn wdt_conf_update_en(&mut self) -> WdtConfUpdateEnW<'_, Wdtconfig0Spec> {
        WdtConfUpdateEnW::new(self, 22)
    }
    #[doc = "Bits 23:24 - reg_wdt_stg3."]
    #[inline(always)]
    pub fn wdt_stg3(&mut self) -> WdtStg3W<'_, Wdtconfig0Spec> {
        WdtStg3W::new(self, 23)
    }
    #[doc = "Bits 25:26 - reg_wdt_stg2."]
    #[inline(always)]
    pub fn wdt_stg2(&mut self) -> WdtStg2W<'_, Wdtconfig0Spec> {
        WdtStg2W::new(self, 25)
    }
    #[doc = "Bits 27:28 - reg_wdt_stg1."]
    #[inline(always)]
    pub fn wdt_stg1(&mut self) -> WdtStg1W<'_, Wdtconfig0Spec> {
        WdtStg1W::new(self, 27)
    }
    #[doc = "Bits 29:30 - reg_wdt_stg0."]
    #[inline(always)]
    pub fn wdt_stg0(&mut self) -> WdtStg0W<'_, Wdtconfig0Spec> {
        WdtStg0W::new(self, 29)
    }
    #[doc = "Bit 31 - reg_wdt_en."]
    #[inline(always)]
    pub fn wdt_en(&mut self) -> WdtEnW<'_, Wdtconfig0Spec> {
        WdtEnW::new(self, 31)
    }
}
#[doc = "TIMG_WDTCONFIG0_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`wdtconfig0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wdtconfig0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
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
#[doc = "`reset()` method sets WDTCONFIG0 to value 0x0004_c000"]
impl crate::Resettable for Wdtconfig0Spec {
    const RESET_VALUE: u32 = 0x0004_c000;
}
