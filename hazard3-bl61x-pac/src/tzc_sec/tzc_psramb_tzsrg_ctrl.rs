#[doc = "Register `tzc_psramb_tzsrg_ctrl` reader"]
pub type R = crate::R<TzcPsrambTzsrgCtrlSpec>;
#[doc = "Register `tzc_psramb_tzsrg_ctrl` writer"]
pub type W = crate::W<TzcPsrambTzsrgCtrlSpec>;
#[doc = "Field `tzc_psramb_tzsrg_r0_id_en` reader - "]
pub type TzcPsrambTzsrgR0IdEnR = crate::FieldReader;
#[doc = "Field `tzc_psramb_tzsrg_r0_id_en` writer - "]
pub type TzcPsrambTzsrgR0IdEnW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `tzc_psramb_tzsrg_r1_id_en` reader - "]
pub type TzcPsrambTzsrgR1IdEnR = crate::FieldReader;
#[doc = "Field `tzc_psramb_tzsrg_r1_id_en` writer - "]
pub type TzcPsrambTzsrgR1IdEnW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `tzc_psramb_tzsrg_r2_id_en` reader - "]
pub type TzcPsrambTzsrgR2IdEnR = crate::FieldReader;
#[doc = "Field `tzc_psramb_tzsrg_r2_id_en` writer - "]
pub type TzcPsrambTzsrgR2IdEnW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `tzc_psramb_tzsrg_rx_id_en` reader - "]
pub type TzcPsrambTzsrgRxIdEnR = crate::FieldReader;
#[doc = "Field `tzc_psramb_tzsrg_rx_id_en` writer - "]
pub type TzcPsrambTzsrgRxIdEnW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `tzc_psramb_tzsrg_r0_en` reader - "]
pub type TzcPsrambTzsrgR0EnR = crate::BitReader;
#[doc = "Field `tzc_psramb_tzsrg_r0_en` writer - "]
pub type TzcPsrambTzsrgR0EnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tzc_psramb_tzsrg_r1_en` reader - "]
pub type TzcPsrambTzsrgR1EnR = crate::BitReader;
#[doc = "Field `tzc_psramb_tzsrg_r1_en` writer - "]
pub type TzcPsrambTzsrgR1EnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tzc_psramb_tzsrg_r2_en` reader - "]
pub type TzcPsrambTzsrgR2EnR = crate::BitReader;
#[doc = "Field `tzc_psramb_tzsrg_r2_en` writer - "]
pub type TzcPsrambTzsrgR2EnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tzc_psramb_tzsrg_rx_en` reader - "]
pub type TzcPsrambTzsrgRxEnR = crate::BitReader;
#[doc = "Field `tzc_psramb_tzsrg_rx_en` writer - "]
pub type TzcPsrambTzsrgRxEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tzc_psramb_tzsrg_r0_lock` reader - "]
pub type TzcPsrambTzsrgR0LockR = crate::BitReader;
#[doc = "Field `tzc_psramb_tzsrg_r0_lock` writer - "]
pub type TzcPsrambTzsrgR0LockW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tzc_psramb_tzsrg_r1_lock` reader - "]
pub type TzcPsrambTzsrgR1LockR = crate::BitReader;
#[doc = "Field `tzc_psramb_tzsrg_r1_lock` writer - "]
pub type TzcPsrambTzsrgR1LockW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tzc_psramb_tzsrg_r2_lock` reader - "]
pub type TzcPsrambTzsrgR2LockR = crate::BitReader;
#[doc = "Field `tzc_psramb_tzsrg_r2_lock` writer - "]
pub type TzcPsrambTzsrgR2LockW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tzc_psramb_tzsrg_rx_lock` reader - "]
pub type TzcPsrambTzsrgRxLockR = crate::BitReader;
#[doc = "Field `tzc_psramb_tzsrg_rx_lock` writer - "]
pub type TzcPsrambTzsrgRxLockW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:3"]
    #[inline(always)]
    pub fn tzc_psramb_tzsrg_r0_id_en(&self) -> TzcPsrambTzsrgR0IdEnR {
        TzcPsrambTzsrgR0IdEnR::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:7"]
    #[inline(always)]
    pub fn tzc_psramb_tzsrg_r1_id_en(&self) -> TzcPsrambTzsrgR1IdEnR {
        TzcPsrambTzsrgR1IdEnR::new(((self.bits >> 4) & 0x0f) as u8)
    }
    #[doc = "Bits 8:11"]
    #[inline(always)]
    pub fn tzc_psramb_tzsrg_r2_id_en(&self) -> TzcPsrambTzsrgR2IdEnR {
        TzcPsrambTzsrgR2IdEnR::new(((self.bits >> 8) & 0x0f) as u8)
    }
    #[doc = "Bits 12:15"]
    #[inline(always)]
    pub fn tzc_psramb_tzsrg_rx_id_en(&self) -> TzcPsrambTzsrgRxIdEnR {
        TzcPsrambTzsrgRxIdEnR::new(((self.bits >> 12) & 0x0f) as u8)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn tzc_psramb_tzsrg_r0_en(&self) -> TzcPsrambTzsrgR0EnR {
        TzcPsrambTzsrgR0EnR::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn tzc_psramb_tzsrg_r1_en(&self) -> TzcPsrambTzsrgR1EnR {
        TzcPsrambTzsrgR1EnR::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18"]
    #[inline(always)]
    pub fn tzc_psramb_tzsrg_r2_en(&self) -> TzcPsrambTzsrgR2EnR {
        TzcPsrambTzsrgR2EnR::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19"]
    #[inline(always)]
    pub fn tzc_psramb_tzsrg_rx_en(&self) -> TzcPsrambTzsrgRxEnR {
        TzcPsrambTzsrgRxEnR::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn tzc_psramb_tzsrg_r0_lock(&self) -> TzcPsrambTzsrgR0LockR {
        TzcPsrambTzsrgR0LockR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn tzc_psramb_tzsrg_r1_lock(&self) -> TzcPsrambTzsrgR1LockR {
        TzcPsrambTzsrgR1LockR::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn tzc_psramb_tzsrg_r2_lock(&self) -> TzcPsrambTzsrgR2LockR {
        TzcPsrambTzsrgR2LockR::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27"]
    #[inline(always)]
    pub fn tzc_psramb_tzsrg_rx_lock(&self) -> TzcPsrambTzsrgRxLockR {
        TzcPsrambTzsrgRxLockR::new(((self.bits >> 27) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:3"]
    #[inline(always)]
    pub fn tzc_psramb_tzsrg_r0_id_en(&mut self) -> TzcPsrambTzsrgR0IdEnW<'_, TzcPsrambTzsrgCtrlSpec> {
        TzcPsrambTzsrgR0IdEnW::new(self, 0)
    }
    #[doc = "Bits 4:7"]
    #[inline(always)]
    pub fn tzc_psramb_tzsrg_r1_id_en(&mut self) -> TzcPsrambTzsrgR1IdEnW<'_, TzcPsrambTzsrgCtrlSpec> {
        TzcPsrambTzsrgR1IdEnW::new(self, 4)
    }
    #[doc = "Bits 8:11"]
    #[inline(always)]
    pub fn tzc_psramb_tzsrg_r2_id_en(&mut self) -> TzcPsrambTzsrgR2IdEnW<'_, TzcPsrambTzsrgCtrlSpec> {
        TzcPsrambTzsrgR2IdEnW::new(self, 8)
    }
    #[doc = "Bits 12:15"]
    #[inline(always)]
    pub fn tzc_psramb_tzsrg_rx_id_en(&mut self) -> TzcPsrambTzsrgRxIdEnW<'_, TzcPsrambTzsrgCtrlSpec> {
        TzcPsrambTzsrgRxIdEnW::new(self, 12)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn tzc_psramb_tzsrg_r0_en(&mut self) -> TzcPsrambTzsrgR0EnW<'_, TzcPsrambTzsrgCtrlSpec> {
        TzcPsrambTzsrgR0EnW::new(self, 16)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn tzc_psramb_tzsrg_r1_en(&mut self) -> TzcPsrambTzsrgR1EnW<'_, TzcPsrambTzsrgCtrlSpec> {
        TzcPsrambTzsrgR1EnW::new(self, 17)
    }
    #[doc = "Bit 18"]
    #[inline(always)]
    pub fn tzc_psramb_tzsrg_r2_en(&mut self) -> TzcPsrambTzsrgR2EnW<'_, TzcPsrambTzsrgCtrlSpec> {
        TzcPsrambTzsrgR2EnW::new(self, 18)
    }
    #[doc = "Bit 19"]
    #[inline(always)]
    pub fn tzc_psramb_tzsrg_rx_en(&mut self) -> TzcPsrambTzsrgRxEnW<'_, TzcPsrambTzsrgCtrlSpec> {
        TzcPsrambTzsrgRxEnW::new(self, 19)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn tzc_psramb_tzsrg_r0_lock(&mut self) -> TzcPsrambTzsrgR0LockW<'_, TzcPsrambTzsrgCtrlSpec> {
        TzcPsrambTzsrgR0LockW::new(self, 24)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn tzc_psramb_tzsrg_r1_lock(&mut self) -> TzcPsrambTzsrgR1LockW<'_, TzcPsrambTzsrgCtrlSpec> {
        TzcPsrambTzsrgR1LockW::new(self, 25)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn tzc_psramb_tzsrg_r2_lock(&mut self) -> TzcPsrambTzsrgR2LockW<'_, TzcPsrambTzsrgCtrlSpec> {
        TzcPsrambTzsrgR2LockW::new(self, 26)
    }
    #[doc = "Bit 27"]
    #[inline(always)]
    pub fn tzc_psramb_tzsrg_rx_lock(&mut self) -> TzcPsrambTzsrgRxLockW<'_, TzcPsrambTzsrgCtrlSpec> {
        TzcPsrambTzsrgRxLockW::new(self, 27)
    }
}
#[doc = "tzc_psramb_tzsrg_ctrl register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_psramb_tzsrg_ctrl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_psramb_tzsrg_ctrl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TzcPsrambTzsrgCtrlSpec;
impl crate::RegisterSpec for TzcPsrambTzsrgCtrlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`tzc_psramb_tzsrg_ctrl::R`](R) reader structure"]
impl crate::Readable for TzcPsrambTzsrgCtrlSpec {}
#[doc = "`write(|w| ..)` method takes [`tzc_psramb_tzsrg_ctrl::W`](W) writer structure"]
impl crate::Writable for TzcPsrambTzsrgCtrlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets tzc_psramb_tzsrg_ctrl to value 0xffff"]
impl crate::Resettable for TzcPsrambTzsrgCtrlSpec {
    const RESET_VALUE: u32 = 0xffff;
}
