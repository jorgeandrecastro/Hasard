#[doc = "Register `tzc_rom_tzsrg_ctrl` reader"]
pub type R = crate::R<TzcRomTzsrgCtrlSpec>;
#[doc = "Register `tzc_rom_tzsrg_ctrl` writer"]
pub type W = crate::W<TzcRomTzsrgCtrlSpec>;
#[doc = "Field `tzc_rom_tzsrg_r0_id_en` reader - "]
pub type TzcRomTzsrgR0IdEnR = crate::FieldReader;
#[doc = "Field `tzc_rom_tzsrg_r0_id_en` writer - "]
pub type TzcRomTzsrgR0IdEnW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `tzc_rom_tzsrg_r1_id_en` reader - "]
pub type TzcRomTzsrgR1IdEnR = crate::FieldReader;
#[doc = "Field `tzc_rom_tzsrg_r1_id_en` writer - "]
pub type TzcRomTzsrgR1IdEnW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `tzc_rom_tzsrg_r2_id_en` reader - "]
pub type TzcRomTzsrgR2IdEnR = crate::FieldReader;
#[doc = "Field `tzc_rom_tzsrg_r2_id_en` writer - "]
pub type TzcRomTzsrgR2IdEnW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `tzc_rom_tzsrg_rx_id_en` reader - "]
pub type TzcRomTzsrgRxIdEnR = crate::FieldReader;
#[doc = "Field `tzc_rom_tzsrg_rx_id_en` writer - "]
pub type TzcRomTzsrgRxIdEnW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `tzc_rom_tzsrg_r0_en` reader - "]
pub type TzcRomTzsrgR0EnR = crate::BitReader;
#[doc = "Field `tzc_rom_tzsrg_r0_en` writer - "]
pub type TzcRomTzsrgR0EnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tzc_rom_tzsrg_r1_en` reader - "]
pub type TzcRomTzsrgR1EnR = crate::BitReader;
#[doc = "Field `tzc_rom_tzsrg_r1_en` writer - "]
pub type TzcRomTzsrgR1EnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tzc_rom_tzsrg_r2_en` reader - "]
pub type TzcRomTzsrgR2EnR = crate::BitReader;
#[doc = "Field `tzc_rom_tzsrg_r2_en` writer - "]
pub type TzcRomTzsrgR2EnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tzc_rom_tzsrg_rx_en` reader - "]
pub type TzcRomTzsrgRxEnR = crate::BitReader;
#[doc = "Field `tzc_rom_tzsrg_rx_en` writer - "]
pub type TzcRomTzsrgRxEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tzc_bus_rmp_en` reader - "]
pub type TzcBusRmpEnR = crate::BitReader;
#[doc = "Field `tzc_bus_rmp_en` writer - "]
pub type TzcBusRmpEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tzc_bus_rmp_en_lock` reader - "]
pub type TzcBusRmpEnLockR = crate::BitReader;
#[doc = "Field `tzc_bus_rmp_en_lock` writer - "]
pub type TzcBusRmpEnLockW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tzc_rom_tzsrg_r0_lock` reader - "]
pub type TzcRomTzsrgR0LockR = crate::BitReader;
#[doc = "Field `tzc_rom_tzsrg_r0_lock` writer - "]
pub type TzcRomTzsrgR0LockW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tzc_rom_tzsrg_r1_lock` reader - "]
pub type TzcRomTzsrgR1LockR = crate::BitReader;
#[doc = "Field `tzc_rom_tzsrg_r1_lock` writer - "]
pub type TzcRomTzsrgR1LockW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tzc_rom_tzsrg_r2_lock` reader - "]
pub type TzcRomTzsrgR2LockR = crate::BitReader;
#[doc = "Field `tzc_rom_tzsrg_r2_lock` writer - "]
pub type TzcRomTzsrgR2LockW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tzc_rom_tzsrg_rx_lock` reader - "]
pub type TzcRomTzsrgRxLockR = crate::BitReader;
#[doc = "Field `tzc_rom_tzsrg_rx_lock` writer - "]
pub type TzcRomTzsrgRxLockW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tzc_sboot_done` reader - "]
pub type TzcSbootDoneR = crate::FieldReader;
#[doc = "Field `tzc_sboot_done` writer - "]
pub type TzcSbootDoneW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
impl R {
    #[doc = "Bits 0:3"]
    #[inline(always)]
    pub fn tzc_rom_tzsrg_r0_id_en(&self) -> TzcRomTzsrgR0IdEnR {
        TzcRomTzsrgR0IdEnR::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:7"]
    #[inline(always)]
    pub fn tzc_rom_tzsrg_r1_id_en(&self) -> TzcRomTzsrgR1IdEnR {
        TzcRomTzsrgR1IdEnR::new(((self.bits >> 4) & 0x0f) as u8)
    }
    #[doc = "Bits 8:11"]
    #[inline(always)]
    pub fn tzc_rom_tzsrg_r2_id_en(&self) -> TzcRomTzsrgR2IdEnR {
        TzcRomTzsrgR2IdEnR::new(((self.bits >> 8) & 0x0f) as u8)
    }
    #[doc = "Bits 12:15"]
    #[inline(always)]
    pub fn tzc_rom_tzsrg_rx_id_en(&self) -> TzcRomTzsrgRxIdEnR {
        TzcRomTzsrgRxIdEnR::new(((self.bits >> 12) & 0x0f) as u8)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn tzc_rom_tzsrg_r0_en(&self) -> TzcRomTzsrgR0EnR {
        TzcRomTzsrgR0EnR::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn tzc_rom_tzsrg_r1_en(&self) -> TzcRomTzsrgR1EnR {
        TzcRomTzsrgR1EnR::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18"]
    #[inline(always)]
    pub fn tzc_rom_tzsrg_r2_en(&self) -> TzcRomTzsrgR2EnR {
        TzcRomTzsrgR2EnR::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19"]
    #[inline(always)]
    pub fn tzc_rom_tzsrg_rx_en(&self) -> TzcRomTzsrgRxEnR {
        TzcRomTzsrgRxEnR::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn tzc_bus_rmp_en(&self) -> TzcBusRmpEnR {
        TzcBusRmpEnR::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23"]
    #[inline(always)]
    pub fn tzc_bus_rmp_en_lock(&self) -> TzcBusRmpEnLockR {
        TzcBusRmpEnLockR::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn tzc_rom_tzsrg_r0_lock(&self) -> TzcRomTzsrgR0LockR {
        TzcRomTzsrgR0LockR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn tzc_rom_tzsrg_r1_lock(&self) -> TzcRomTzsrgR1LockR {
        TzcRomTzsrgR1LockR::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn tzc_rom_tzsrg_r2_lock(&self) -> TzcRomTzsrgR2LockR {
        TzcRomTzsrgR2LockR::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27"]
    #[inline(always)]
    pub fn tzc_rom_tzsrg_rx_lock(&self) -> TzcRomTzsrgRxLockR {
        TzcRomTzsrgRxLockR::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bits 28:31"]
    #[inline(always)]
    pub fn tzc_sboot_done(&self) -> TzcSbootDoneR {
        TzcSbootDoneR::new(((self.bits >> 28) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:3"]
    #[inline(always)]
    pub fn tzc_rom_tzsrg_r0_id_en(&mut self) -> TzcRomTzsrgR0IdEnW<'_, TzcRomTzsrgCtrlSpec> {
        TzcRomTzsrgR0IdEnW::new(self, 0)
    }
    #[doc = "Bits 4:7"]
    #[inline(always)]
    pub fn tzc_rom_tzsrg_r1_id_en(&mut self) -> TzcRomTzsrgR1IdEnW<'_, TzcRomTzsrgCtrlSpec> {
        TzcRomTzsrgR1IdEnW::new(self, 4)
    }
    #[doc = "Bits 8:11"]
    #[inline(always)]
    pub fn tzc_rom_tzsrg_r2_id_en(&mut self) -> TzcRomTzsrgR2IdEnW<'_, TzcRomTzsrgCtrlSpec> {
        TzcRomTzsrgR2IdEnW::new(self, 8)
    }
    #[doc = "Bits 12:15"]
    #[inline(always)]
    pub fn tzc_rom_tzsrg_rx_id_en(&mut self) -> TzcRomTzsrgRxIdEnW<'_, TzcRomTzsrgCtrlSpec> {
        TzcRomTzsrgRxIdEnW::new(self, 12)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn tzc_rom_tzsrg_r0_en(&mut self) -> TzcRomTzsrgR0EnW<'_, TzcRomTzsrgCtrlSpec> {
        TzcRomTzsrgR0EnW::new(self, 16)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn tzc_rom_tzsrg_r1_en(&mut self) -> TzcRomTzsrgR1EnW<'_, TzcRomTzsrgCtrlSpec> {
        TzcRomTzsrgR1EnW::new(self, 17)
    }
    #[doc = "Bit 18"]
    #[inline(always)]
    pub fn tzc_rom_tzsrg_r2_en(&mut self) -> TzcRomTzsrgR2EnW<'_, TzcRomTzsrgCtrlSpec> {
        TzcRomTzsrgR2EnW::new(self, 18)
    }
    #[doc = "Bit 19"]
    #[inline(always)]
    pub fn tzc_rom_tzsrg_rx_en(&mut self) -> TzcRomTzsrgRxEnW<'_, TzcRomTzsrgCtrlSpec> {
        TzcRomTzsrgRxEnW::new(self, 19)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn tzc_bus_rmp_en(&mut self) -> TzcBusRmpEnW<'_, TzcRomTzsrgCtrlSpec> {
        TzcBusRmpEnW::new(self, 22)
    }
    #[doc = "Bit 23"]
    #[inline(always)]
    pub fn tzc_bus_rmp_en_lock(&mut self) -> TzcBusRmpEnLockW<'_, TzcRomTzsrgCtrlSpec> {
        TzcBusRmpEnLockW::new(self, 23)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn tzc_rom_tzsrg_r0_lock(&mut self) -> TzcRomTzsrgR0LockW<'_, TzcRomTzsrgCtrlSpec> {
        TzcRomTzsrgR0LockW::new(self, 24)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn tzc_rom_tzsrg_r1_lock(&mut self) -> TzcRomTzsrgR1LockW<'_, TzcRomTzsrgCtrlSpec> {
        TzcRomTzsrgR1LockW::new(self, 25)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn tzc_rom_tzsrg_r2_lock(&mut self) -> TzcRomTzsrgR2LockW<'_, TzcRomTzsrgCtrlSpec> {
        TzcRomTzsrgR2LockW::new(self, 26)
    }
    #[doc = "Bit 27"]
    #[inline(always)]
    pub fn tzc_rom_tzsrg_rx_lock(&mut self) -> TzcRomTzsrgRxLockW<'_, TzcRomTzsrgCtrlSpec> {
        TzcRomTzsrgRxLockW::new(self, 27)
    }
    #[doc = "Bits 28:31"]
    #[inline(always)]
    pub fn tzc_sboot_done(&mut self) -> TzcSbootDoneW<'_, TzcRomTzsrgCtrlSpec> {
        TzcSbootDoneW::new(self, 28)
    }
}
#[doc = "tzc_rom_tzsrg_ctrl register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_rom_tzsrg_ctrl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_rom_tzsrg_ctrl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TzcRomTzsrgCtrlSpec;
impl crate::RegisterSpec for TzcRomTzsrgCtrlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`tzc_rom_tzsrg_ctrl::R`](R) reader structure"]
impl crate::Readable for TzcRomTzsrgCtrlSpec {}
#[doc = "`write(|w| ..)` method takes [`tzc_rom_tzsrg_ctrl::W`](W) writer structure"]
impl crate::Writable for TzcRomTzsrgCtrlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets tzc_rom_tzsrg_ctrl to value 0xffff"]
impl crate::Resettable for TzcRomTzsrgCtrlSpec {
    const RESET_VALUE: u32 = 0xffff;
}
