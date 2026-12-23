#[doc = "Register `plldigcfg0` reader"]
pub type R = crate::R<Plldigcfg0Spec>;
#[doc = "Register `plldigcfg0` writer"]
pub type W = crate::W<Plldigcfg0Spec>;
#[doc = "Field `plldigosel` reader - < PLLDIG output frequency select"]
pub type PlldigoselR = crate::FieldReader;
#[doc = "Field `plldigosel` writer - < PLLDIG output frequency select"]
pub type PlldigoselW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `plldigdiv_sys` reader - < PLLDIG clock divider factor for system clock"]
pub type PlldigdivSysR = crate::FieldReader;
#[doc = "Field `plldigdiv_sys` writer - < PLLDIG clock divider factor for system clock"]
pub type PlldigdivSysW<'a, REG> = crate::FieldWriter<'a, REG, 6>;
impl R {
    #[doc = "Bits 24:25 - < PLLDIG output frequency select"]
    #[inline(always)]
    pub fn plldigosel(&self) -> PlldigoselR {
        PlldigoselR::new(((self.bits >> 24) & 3) as u8)
    }
    #[doc = "Bits 26:31 - < PLLDIG clock divider factor for system clock"]
    #[inline(always)]
    pub fn plldigdiv_sys(&self) -> PlldigdivSysR {
        PlldigdivSysR::new(((self.bits >> 26) & 0x3f) as u8)
    }
}
impl W {
    #[doc = "Bits 24:25 - < PLLDIG output frequency select"]
    #[inline(always)]
    pub fn plldigosel(&mut self) -> PlldigoselW<'_, Plldigcfg0Spec> {
        PlldigoselW::new(self, 24)
    }
    #[doc = "Bits 26:31 - < PLLDIG clock divider factor for system clock"]
    #[inline(always)]
    pub fn plldigdiv_sys(&mut self) -> PlldigdivSysW<'_, Plldigcfg0Spec> {
        PlldigdivSysW::new(self, 26)
    }
}
#[doc = "< PLLDIG clock configuration register\n\nYou can [`read`](crate::Reg::read) this register and get [`plldigcfg0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`plldigcfg0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Plldigcfg0Spec;
impl crate::RegisterSpec for Plldigcfg0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`plldigcfg0::R`](R) reader structure"]
impl crate::Readable for Plldigcfg0Spec {}
#[doc = "`write(|w| ..)` method takes [`plldigcfg0::W`](W) writer structure"]
impl crate::Writable for Plldigcfg0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets plldigcfg0 to value 0"]
impl crate::Resettable for Plldigcfg0Spec {}
