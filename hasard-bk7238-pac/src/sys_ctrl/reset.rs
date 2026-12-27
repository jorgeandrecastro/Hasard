#[doc = "Register `reset` reader"]
pub type R = crate::R<ResetSpec>;
#[doc = "Register `reset` writer"]
pub type W = crate::W<ResetSpec>;
#[doc = "Field `modem_subchip_reset_bit` reader - "]
pub type ModemSubchipResetBitR = crate::BitReader;
#[doc = "Field `modem_subchip_reset_bit` writer - "]
pub type ModemSubchipResetBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `mac_subsys_reset_bit` reader - "]
pub type MacSubsysResetBitR = crate::BitReader;
#[doc = "Field `mac_subsys_reset_bit` writer - "]
pub type MacSubsysResetBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `modem_core_reset_bit` reader - "]
pub type ModemCoreResetBitR = crate::BitReader;
#[doc = "Field `modem_core_reset_bit` writer - "]
pub type ModemCoreResetBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `mac_wakeup_arm` reader - "]
pub type MacWakeupArmR = crate::BitReader;
#[doc = "Field `mac_wakeup_arm` writer - "]
pub type MacWakeupArmW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ble_subsys_reset` reader - "]
pub type BleSubsysResetR = crate::BitReader;
#[doc = "Field `ble_subsys_reset` writer - "]
pub type BleSubsysResetW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `boot_mode_bit` reader - "]
pub type BootModeBitR = crate::BitReader;
#[doc = "Field `boot_mode_bit` writer - "]
pub type BootModeBitW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn modem_subchip_reset_bit(&self) -> ModemSubchipResetBitR {
        ModemSubchipResetBitR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn mac_subsys_reset_bit(&self) -> MacSubsysResetBitR {
        MacSubsysResetBitR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn modem_core_reset_bit(&self) -> ModemCoreResetBitR {
        ModemCoreResetBitR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn mac_wakeup_arm(&self) -> MacWakeupArmR {
        MacWakeupArmR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn ble_subsys_reset(&self) -> BleSubsysResetR {
        BleSubsysResetR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn boot_mode_bit(&self) -> BootModeBitR {
        BootModeBitR::new(((self.bits >> 9) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn modem_subchip_reset_bit(&mut self) -> ModemSubchipResetBitW<'_, ResetSpec> {
        ModemSubchipResetBitW::new(self, 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn mac_subsys_reset_bit(&mut self) -> MacSubsysResetBitW<'_, ResetSpec> {
        MacSubsysResetBitW::new(self, 2)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn modem_core_reset_bit(&mut self) -> ModemCoreResetBitW<'_, ResetSpec> {
        ModemCoreResetBitW::new(self, 6)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn mac_wakeup_arm(&mut self) -> MacWakeupArmW<'_, ResetSpec> {
        MacWakeupArmW::new(self, 7)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn ble_subsys_reset(&mut self) -> BleSubsysResetW<'_, ResetSpec> {
        BleSubsysResetW::new(self, 8)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn boot_mode_bit(&mut self) -> BootModeBitW<'_, ResetSpec> {
        BootModeBitW::new(self, 9)
    }
}
#[doc = "reset register\n\nYou can [`read`](crate::Reg::read) this register and get [`reset::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`reset::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ResetSpec;
impl crate::RegisterSpec for ResetSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`reset::R`](R) reader structure"]
impl crate::Readable for ResetSpec {}
#[doc = "`write(|w| ..)` method takes [`reset::W`](W) writer structure"]
impl crate::Writable for ResetSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets reset to value 0"]
impl crate::Resettable for ResetSpec {}
