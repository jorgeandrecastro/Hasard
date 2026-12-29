#[doc = "Register `CLKGATE_FORCE_ON` reader"]
pub type R = crate::R<ClkgateForceOnSpec>;
#[doc = "Register `CLKGATE_FORCE_ON` writer"]
pub type W = crate::W<ClkgateForceOnSpec>;
#[doc = "Field `ROM_CLKGATE_FORCE_ON` reader - reg_rom_clkgate_force_on"]
pub type RomClkgateForceOnR = crate::FieldReader;
#[doc = "Field `ROM_CLKGATE_FORCE_ON` writer - reg_rom_clkgate_force_on"]
pub type RomClkgateForceOnW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `SRAM_CLKGATE_FORCE_ON` reader - reg_sram_clkgate_force_on"]
pub type SramClkgateForceOnR = crate::FieldReader;
#[doc = "Field `SRAM_CLKGATE_FORCE_ON` writer - reg_sram_clkgate_force_on"]
pub type SramClkgateForceOnW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
impl R {
    #[doc = "Bits 0:1 - reg_rom_clkgate_force_on"]
    #[inline(always)]
    pub fn rom_clkgate_force_on(&self) -> RomClkgateForceOnR {
        RomClkgateForceOnR::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 2:5 - reg_sram_clkgate_force_on"]
    #[inline(always)]
    pub fn sram_clkgate_force_on(&self) -> SramClkgateForceOnR {
        SramClkgateForceOnR::new(((self.bits >> 2) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:1 - reg_rom_clkgate_force_on"]
    #[inline(always)]
    pub fn rom_clkgate_force_on(&mut self) -> RomClkgateForceOnW<'_, ClkgateForceOnSpec> {
        RomClkgateForceOnW::new(self, 0)
    }
    #[doc = "Bits 2:5 - reg_sram_clkgate_force_on"]
    #[inline(always)]
    pub fn sram_clkgate_force_on(&mut self) -> SramClkgateForceOnW<'_, ClkgateForceOnSpec> {
        SramClkgateForceOnW::new(self, 2)
    }
}
#[doc = "APB_CTRL_CLKGATE_FORCE_ON_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`clkgate_force_on::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`clkgate_force_on::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ClkgateForceOnSpec;
impl crate::RegisterSpec for ClkgateForceOnSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`clkgate_force_on::R`](R) reader structure"]
impl crate::Readable for ClkgateForceOnSpec {}
#[doc = "`write(|w| ..)` method takes [`clkgate_force_on::W`](W) writer structure"]
impl crate::Writable for ClkgateForceOnSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CLKGATE_FORCE_ON to value 0x3f"]
impl crate::Resettable for ClkgateForceOnSpec {
    const RESET_VALUE: u32 = 0x3f;
}
