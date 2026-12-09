#[doc = "Register `tzc_rom_tzsrg_r0` reader"]
pub type R = crate::R<TzcRomTzsrgR0Spec>;
#[doc = "Register `tzc_rom_tzsrg_r0` writer"]
pub type W = crate::W<TzcRomTzsrgR0Spec>;
#[doc = "Field `tzc_rom_tzsrg_r0_end` reader - "]
pub type TzcRomTzsrgR0EndR = crate::FieldReader<u16>;
#[doc = "Field `tzc_rom_tzsrg_r0_end` writer - "]
pub type TzcRomTzsrgR0EndW<'a, REG> = crate::FieldWriter<'a, REG, 10, u16>;
#[doc = "Field `tzc_rom_tzsrg_r0_start` reader - "]
pub type TzcRomTzsrgR0StartR = crate::FieldReader<u16>;
#[doc = "Field `tzc_rom_tzsrg_r0_start` writer - "]
pub type TzcRomTzsrgR0StartW<'a, REG> = crate::FieldWriter<'a, REG, 10, u16>;
impl R {
    #[doc = "Bits 0:9"]
    #[inline(always)]
    pub fn tzc_rom_tzsrg_r0_end(&self) -> TzcRomTzsrgR0EndR {
        TzcRomTzsrgR0EndR::new((self.bits & 0x03ff) as u16)
    }
    #[doc = "Bits 16:25"]
    #[inline(always)]
    pub fn tzc_rom_tzsrg_r0_start(&self) -> TzcRomTzsrgR0StartR {
        TzcRomTzsrgR0StartR::new(((self.bits >> 16) & 0x03ff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:9"]
    #[inline(always)]
    pub fn tzc_rom_tzsrg_r0_end(&mut self) -> TzcRomTzsrgR0EndW<'_, TzcRomTzsrgR0Spec> {
        TzcRomTzsrgR0EndW::new(self, 0)
    }
    #[doc = "Bits 16:25"]
    #[inline(always)]
    pub fn tzc_rom_tzsrg_r0_start(&mut self) -> TzcRomTzsrgR0StartW<'_, TzcRomTzsrgR0Spec> {
        TzcRomTzsrgR0StartW::new(self, 16)
    }
}
#[doc = "tzc_rom_tzsrg_r0 register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_rom_tzsrg_r0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_rom_tzsrg_r0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TzcRomTzsrgR0Spec;
impl crate::RegisterSpec for TzcRomTzsrgR0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`tzc_rom_tzsrg_r0::R`](R) reader structure"]
impl crate::Readable for TzcRomTzsrgR0Spec {}
#[doc = "`write(|w| ..)` method takes [`tzc_rom_tzsrg_r0::W`](W) writer structure"]
impl crate::Writable for TzcRomTzsrgR0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets tzc_rom_tzsrg_r0 to value 0x03ff"]
impl crate::Resettable for TzcRomTzsrgR0Spec {
    const RESET_VALUE: u32 = 0x03ff;
}
