#[doc = "Register `DIG_ISO` reader"]
pub type R = crate::R<DigIsoSpec>;
#[doc = "Register `DIG_ISO` writer"]
pub type W = crate::W<DigIsoSpec>;
#[doc = "Field `FORCE_OFF` reader - DIG_ISO force off"]
pub type ForceOffR = crate::BitReader;
#[doc = "Field `FORCE_OFF` writer - DIG_ISO force off"]
pub type ForceOffW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FORCE_ON` reader - DIG_ISO force on"]
pub type ForceOnR = crate::BitReader;
#[doc = "Field `FORCE_ON` writer - DIG_ISO force on"]
pub type ForceOnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `DG_PAD_AUTOHOLD` reader - read only register to indicate digital pad auto-hold status"]
pub type DgPadAutoholdR = crate::BitReader;
#[doc = "Field `CLR_DG_PAD_AUTOHOLD` writer - wtite only register to clear digital pad auto-hold"]
pub type ClrDgPadAutoholdW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `DG_PAD_AUTOHOLD_EN` reader - digital pad enable auto-hold"]
pub type DgPadAutoholdEnR = crate::BitReader;
#[doc = "Field `DG_PAD_AUTOHOLD_EN` writer - digital pad enable auto-hold"]
pub type DgPadAutoholdEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `DG_PAD_FORCE_NOISO` reader - digital pad force no ISO"]
pub type DgPadForceNoisoR = crate::BitReader;
#[doc = "Field `DG_PAD_FORCE_NOISO` writer - digital pad force no ISO"]
pub type DgPadForceNoisoW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `DG_PAD_FORCE_ISO` reader - digital pad force ISO"]
pub type DgPadForceIsoR = crate::BitReader;
#[doc = "Field `DG_PAD_FORCE_ISO` writer - digital pad force ISO"]
pub type DgPadForceIsoW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `DG_PAD_FORCE_UNHOLD` reader - digital pad force un-hold"]
pub type DgPadForceUnholdR = crate::BitReader;
#[doc = "Field `DG_PAD_FORCE_UNHOLD` writer - digital pad force un-hold"]
pub type DgPadForceUnholdW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `DG_PAD_FORCE_HOLD` reader - digital pad force hold"]
pub type DgPadForceHoldR = crate::BitReader;
#[doc = "Field `DG_PAD_FORCE_HOLD` writer - digital pad force hold"]
pub type DgPadForceHoldW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `BT_FORCE_ISO` reader - bt force ISO"]
pub type BtForceIsoR = crate::BitReader;
#[doc = "Field `BT_FORCE_ISO` writer - bt force ISO"]
pub type BtForceIsoW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `BT_FORCE_NOISO` reader - bt force no ISO"]
pub type BtForceNoisoR = crate::BitReader;
#[doc = "Field `BT_FORCE_NOISO` writer - bt force no ISO"]
pub type BtForceNoisoW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `DG_PERI_FORCE_ISO` reader - Digital peri force ISO"]
pub type DgPeriForceIsoR = crate::BitReader;
#[doc = "Field `DG_PERI_FORCE_ISO` writer - Digital peri force ISO"]
pub type DgPeriForceIsoW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `DG_PERI_FORCE_NOISO` reader - digital peri force no ISO"]
pub type DgPeriForceNoisoR = crate::BitReader;
#[doc = "Field `DG_PERI_FORCE_NOISO` writer - digital peri force no ISO"]
pub type DgPeriForceNoisoW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CPU_TOP_FORCE_ISO` reader - cpu force ISO"]
pub type CpuTopForceIsoR = crate::BitReader;
#[doc = "Field `CPU_TOP_FORCE_ISO` writer - cpu force ISO"]
pub type CpuTopForceIsoW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CPU_TOP_FORCE_NOISO` reader - cpu force no ISO"]
pub type CpuTopForceNoisoR = crate::BitReader;
#[doc = "Field `CPU_TOP_FORCE_NOISO` writer - cpu force no ISO"]
pub type CpuTopForceNoisoW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `WIFI_FORCE_ISO` reader - wifi force ISO"]
pub type WifiForceIsoR = crate::BitReader;
#[doc = "Field `WIFI_FORCE_ISO` writer - wifi force ISO"]
pub type WifiForceIsoW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `WIFI_FORCE_NOISO` reader - wifi force no ISO"]
pub type WifiForceNoisoR = crate::BitReader;
#[doc = "Field `WIFI_FORCE_NOISO` writer - wifi force no ISO"]
pub type WifiForceNoisoW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `DG_WRAP_FORCE_ISO` reader - digital core force ISO"]
pub type DgWrapForceIsoR = crate::BitReader;
#[doc = "Field `DG_WRAP_FORCE_ISO` writer - digital core force ISO"]
pub type DgWrapForceIsoW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `DG_WRAP_FORCE_NOISO` reader - digital core force no ISO"]
pub type DgWrapForceNoisoR = crate::BitReader;
#[doc = "Field `DG_WRAP_FORCE_NOISO` writer - digital core force no ISO"]
pub type DgWrapForceNoisoW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 7 - DIG_ISO force off"]
    #[inline(always)]
    pub fn force_off(&self) -> ForceOffR {
        ForceOffR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - DIG_ISO force on"]
    #[inline(always)]
    pub fn force_on(&self) -> ForceOnR {
        ForceOnR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - read only register to indicate digital pad auto-hold status"]
    #[inline(always)]
    pub fn dg_pad_autohold(&self) -> DgPadAutoholdR {
        DgPadAutoholdR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 11 - digital pad enable auto-hold"]
    #[inline(always)]
    pub fn dg_pad_autohold_en(&self) -> DgPadAutoholdEnR {
        DgPadAutoholdEnR::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - digital pad force no ISO"]
    #[inline(always)]
    pub fn dg_pad_force_noiso(&self) -> DgPadForceNoisoR {
        DgPadForceNoisoR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - digital pad force ISO"]
    #[inline(always)]
    pub fn dg_pad_force_iso(&self) -> DgPadForceIsoR {
        DgPadForceIsoR::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - digital pad force un-hold"]
    #[inline(always)]
    pub fn dg_pad_force_unhold(&self) -> DgPadForceUnholdR {
        DgPadForceUnholdR::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - digital pad force hold"]
    #[inline(always)]
    pub fn dg_pad_force_hold(&self) -> DgPadForceHoldR {
        DgPadForceHoldR::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 22 - bt force ISO"]
    #[inline(always)]
    pub fn bt_force_iso(&self) -> BtForceIsoR {
        BtForceIsoR::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - bt force no ISO"]
    #[inline(always)]
    pub fn bt_force_noiso(&self) -> BtForceNoisoR {
        BtForceNoisoR::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - Digital peri force ISO"]
    #[inline(always)]
    pub fn dg_peri_force_iso(&self) -> DgPeriForceIsoR {
        DgPeriForceIsoR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - digital peri force no ISO"]
    #[inline(always)]
    pub fn dg_peri_force_noiso(&self) -> DgPeriForceNoisoR {
        DgPeriForceNoisoR::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - cpu force ISO"]
    #[inline(always)]
    pub fn cpu_top_force_iso(&self) -> CpuTopForceIsoR {
        CpuTopForceIsoR::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - cpu force no ISO"]
    #[inline(always)]
    pub fn cpu_top_force_noiso(&self) -> CpuTopForceNoisoR {
        CpuTopForceNoisoR::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - wifi force ISO"]
    #[inline(always)]
    pub fn wifi_force_iso(&self) -> WifiForceIsoR {
        WifiForceIsoR::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - wifi force no ISO"]
    #[inline(always)]
    pub fn wifi_force_noiso(&self) -> WifiForceNoisoR {
        WifiForceNoisoR::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - digital core force ISO"]
    #[inline(always)]
    pub fn dg_wrap_force_iso(&self) -> DgWrapForceIsoR {
        DgWrapForceIsoR::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - digital core force no ISO"]
    #[inline(always)]
    pub fn dg_wrap_force_noiso(&self) -> DgWrapForceNoisoR {
        DgWrapForceNoisoR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 7 - DIG_ISO force off"]
    #[inline(always)]
    pub fn force_off(&mut self) -> ForceOffW<'_, DigIsoSpec> {
        ForceOffW::new(self, 7)
    }
    #[doc = "Bit 8 - DIG_ISO force on"]
    #[inline(always)]
    pub fn force_on(&mut self) -> ForceOnW<'_, DigIsoSpec> {
        ForceOnW::new(self, 8)
    }
    #[doc = "Bit 10 - wtite only register to clear digital pad auto-hold"]
    #[inline(always)]
    pub fn clr_dg_pad_autohold(&mut self) -> ClrDgPadAutoholdW<'_, DigIsoSpec> {
        ClrDgPadAutoholdW::new(self, 10)
    }
    #[doc = "Bit 11 - digital pad enable auto-hold"]
    #[inline(always)]
    pub fn dg_pad_autohold_en(&mut self) -> DgPadAutoholdEnW<'_, DigIsoSpec> {
        DgPadAutoholdEnW::new(self, 11)
    }
    #[doc = "Bit 12 - digital pad force no ISO"]
    #[inline(always)]
    pub fn dg_pad_force_noiso(&mut self) -> DgPadForceNoisoW<'_, DigIsoSpec> {
        DgPadForceNoisoW::new(self, 12)
    }
    #[doc = "Bit 13 - digital pad force ISO"]
    #[inline(always)]
    pub fn dg_pad_force_iso(&mut self) -> DgPadForceIsoW<'_, DigIsoSpec> {
        DgPadForceIsoW::new(self, 13)
    }
    #[doc = "Bit 14 - digital pad force un-hold"]
    #[inline(always)]
    pub fn dg_pad_force_unhold(&mut self) -> DgPadForceUnholdW<'_, DigIsoSpec> {
        DgPadForceUnholdW::new(self, 14)
    }
    #[doc = "Bit 15 - digital pad force hold"]
    #[inline(always)]
    pub fn dg_pad_force_hold(&mut self) -> DgPadForceHoldW<'_, DigIsoSpec> {
        DgPadForceHoldW::new(self, 15)
    }
    #[doc = "Bit 22 - bt force ISO"]
    #[inline(always)]
    pub fn bt_force_iso(&mut self) -> BtForceIsoW<'_, DigIsoSpec> {
        BtForceIsoW::new(self, 22)
    }
    #[doc = "Bit 23 - bt force no ISO"]
    #[inline(always)]
    pub fn bt_force_noiso(&mut self) -> BtForceNoisoW<'_, DigIsoSpec> {
        BtForceNoisoW::new(self, 23)
    }
    #[doc = "Bit 24 - Digital peri force ISO"]
    #[inline(always)]
    pub fn dg_peri_force_iso(&mut self) -> DgPeriForceIsoW<'_, DigIsoSpec> {
        DgPeriForceIsoW::new(self, 24)
    }
    #[doc = "Bit 25 - digital peri force no ISO"]
    #[inline(always)]
    pub fn dg_peri_force_noiso(&mut self) -> DgPeriForceNoisoW<'_, DigIsoSpec> {
        DgPeriForceNoisoW::new(self, 25)
    }
    #[doc = "Bit 26 - cpu force ISO"]
    #[inline(always)]
    pub fn cpu_top_force_iso(&mut self) -> CpuTopForceIsoW<'_, DigIsoSpec> {
        CpuTopForceIsoW::new(self, 26)
    }
    #[doc = "Bit 27 - cpu force no ISO"]
    #[inline(always)]
    pub fn cpu_top_force_noiso(&mut self) -> CpuTopForceNoisoW<'_, DigIsoSpec> {
        CpuTopForceNoisoW::new(self, 27)
    }
    #[doc = "Bit 28 - wifi force ISO"]
    #[inline(always)]
    pub fn wifi_force_iso(&mut self) -> WifiForceIsoW<'_, DigIsoSpec> {
        WifiForceIsoW::new(self, 28)
    }
    #[doc = "Bit 29 - wifi force no ISO"]
    #[inline(always)]
    pub fn wifi_force_noiso(&mut self) -> WifiForceNoisoW<'_, DigIsoSpec> {
        WifiForceNoisoW::new(self, 29)
    }
    #[doc = "Bit 30 - digital core force ISO"]
    #[inline(always)]
    pub fn dg_wrap_force_iso(&mut self) -> DgWrapForceIsoW<'_, DigIsoSpec> {
        DgWrapForceIsoW::new(self, 30)
    }
    #[doc = "Bit 31 - digital core force no ISO"]
    #[inline(always)]
    pub fn dg_wrap_force_noiso(&mut self) -> DgWrapForceNoisoW<'_, DigIsoSpec> {
        DgWrapForceNoisoW::new(self, 31)
    }
}
#[doc = "rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`dig_iso::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dig_iso::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DigIsoSpec;
impl crate::RegisterSpec for DigIsoSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dig_iso::R`](R) reader structure"]
impl crate::Readable for DigIsoSpec {}
#[doc = "`write(|w| ..)` method takes [`dig_iso::W`](W) writer structure"]
impl crate::Writable for DigIsoSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DIG_ISO to value 0xaa80_5080"]
impl crate::Resettable for DigIsoSpec {
    const RESET_VALUE: u32 = 0xaa80_5080;
}
