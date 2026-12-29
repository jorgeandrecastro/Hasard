#[doc = "Register `MEM_POWER_DOWN` reader"]
pub type R = crate::R<MemPowerDownSpec>;
#[doc = "Register `MEM_POWER_DOWN` writer"]
pub type W = crate::W<MemPowerDownSpec>;
#[doc = "Field `ROM_POWER_DOWN` reader - reg_rom_power_down"]
pub type RomPowerDownR = crate::FieldReader;
#[doc = "Field `ROM_POWER_DOWN` writer - reg_rom_power_down"]
pub type RomPowerDownW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `SRAM_POWER_DOWN` reader - reg_sram_power_down"]
pub type SramPowerDownR = crate::FieldReader;
#[doc = "Field `SRAM_POWER_DOWN` writer - reg_sram_power_down"]
pub type SramPowerDownW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
impl R {
    #[doc = "Bits 0:1 - reg_rom_power_down"]
    #[inline(always)]
    pub fn rom_power_down(&self) -> RomPowerDownR {
        RomPowerDownR::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 2:5 - reg_sram_power_down"]
    #[inline(always)]
    pub fn sram_power_down(&self) -> SramPowerDownR {
        SramPowerDownR::new(((self.bits >> 2) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:1 - reg_rom_power_down"]
    #[inline(always)]
    pub fn rom_power_down(&mut self) -> RomPowerDownW<'_, MemPowerDownSpec> {
        RomPowerDownW::new(self, 0)
    }
    #[doc = "Bits 2:5 - reg_sram_power_down"]
    #[inline(always)]
    pub fn sram_power_down(&mut self) -> SramPowerDownW<'_, MemPowerDownSpec> {
        SramPowerDownW::new(self, 2)
    }
}
#[doc = "APB_CTRL_MEM_POWER_DOWN_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`mem_power_down::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mem_power_down::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct MemPowerDownSpec;
impl crate::RegisterSpec for MemPowerDownSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mem_power_down::R`](R) reader structure"]
impl crate::Readable for MemPowerDownSpec {}
#[doc = "`write(|w| ..)` method takes [`mem_power_down::W`](W) writer structure"]
impl crate::Writable for MemPowerDownSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets MEM_POWER_DOWN to value 0"]
impl crate::Resettable for MemPowerDownSpec {}
