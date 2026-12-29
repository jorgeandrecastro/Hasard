#[doc = "Register `RWBT_NMI_MAP` reader"]
pub type R = crate::R<RwbtNmiMapSpec>;
#[doc = "Register `RWBT_NMI_MAP` writer"]
pub type W = crate::W<RwbtNmiMapSpec>;
#[doc = "Field `RWBT_NMI_MAP` reader - reg_core0_rwbt_nmi_map"]
pub type RwbtNmiMapR = crate::FieldReader;
#[doc = "Field `RWBT_NMI_MAP` writer - reg_core0_rwbt_nmi_map"]
pub type RwbtNmiMapW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
impl R {
    #[doc = "Bits 0:4 - reg_core0_rwbt_nmi_map"]
    #[inline(always)]
    pub fn rwbt_nmi_map(&self) -> RwbtNmiMapR {
        RwbtNmiMapR::new((self.bits & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:4 - reg_core0_rwbt_nmi_map"]
    #[inline(always)]
    pub fn rwbt_nmi_map(&mut self) -> RwbtNmiMapW<'_, RwbtNmiMapSpec> {
        RwbtNmiMapW::new(self, 0)
    }
}
#[doc = "rwbt_nmi intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`rwbt_nmi_map::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rwbt_nmi_map::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RwbtNmiMapSpec;
impl crate::RegisterSpec for RwbtNmiMapSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rwbt_nmi_map::R`](R) reader structure"]
impl crate::Readable for RwbtNmiMapSpec {}
#[doc = "`write(|w| ..)` method takes [`rwbt_nmi_map::W`](W) writer structure"]
impl crate::Writable for RwbtNmiMapSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets RWBT_NMI_MAP to value 0"]
impl crate::Resettable for RwbtNmiMapSpec {}
