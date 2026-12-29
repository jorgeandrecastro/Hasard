#[doc = "Register `MEM_POWER_UP` reader"]
pub type R = crate::R<MemPowerUpSpec>;
#[doc = "Register `MEM_POWER_UP` writer"]
pub type W = crate::W<MemPowerUpSpec>;
#[doc = "Field `ROM_POWER_UP` reader - reg_rom_power_up"]
pub type RomPowerUpR = crate::FieldReader;
#[doc = "Field `ROM_POWER_UP` writer - reg_rom_power_up"]
pub type RomPowerUpW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `SRAM_POWER_UP` reader - reg_sram_power_up"]
pub type SramPowerUpR = crate::FieldReader;
#[doc = "Field `SRAM_POWER_UP` writer - reg_sram_power_up"]
pub type SramPowerUpW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
impl R {
    #[doc = "Bits 0:1 - reg_rom_power_up"]
    #[inline(always)]
    pub fn rom_power_up(&self) -> RomPowerUpR {
        RomPowerUpR::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 2:5 - reg_sram_power_up"]
    #[inline(always)]
    pub fn sram_power_up(&self) -> SramPowerUpR {
        SramPowerUpR::new(((self.bits >> 2) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:1 - reg_rom_power_up"]
    #[inline(always)]
    pub fn rom_power_up(&mut self) -> RomPowerUpW<'_, MemPowerUpSpec> {
        RomPowerUpW::new(self, 0)
    }
    #[doc = "Bits 2:5 - reg_sram_power_up"]
    #[inline(always)]
    pub fn sram_power_up(&mut self) -> SramPowerUpW<'_, MemPowerUpSpec> {
        SramPowerUpW::new(self, 2)
    }
}
#[doc = "APB_CTRL_MEM_POWER_UP_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`mem_power_up::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mem_power_up::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct MemPowerUpSpec;
impl crate::RegisterSpec for MemPowerUpSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mem_power_up::R`](R) reader structure"]
impl crate::Readable for MemPowerUpSpec {}
#[doc = "`write(|w| ..)` method takes [`mem_power_up::W`](W) writer structure"]
impl crate::Writable for MemPowerUpSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets MEM_POWER_UP to value 0x3f"]
impl crate::Resettable for MemPowerUpSpec {
    const RESET_VALUE: u32 = 0x3f;
}
