#[doc = "Register `RWBLE_NMI_MAP` reader"]
pub type R = crate::R<RwbleNmiMapSpec>;
#[doc = "Register `RWBLE_NMI_MAP` writer"]
pub type W = crate::W<RwbleNmiMapSpec>;
#[doc = "Field `RWBLE_NMI_MAP` reader - reg_core0_rwble_nmi_map"]
pub type RwbleNmiMapR = crate::FieldReader;
#[doc = "Field `RWBLE_NMI_MAP` writer - reg_core0_rwble_nmi_map"]
pub type RwbleNmiMapW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
impl R {
    #[doc = "Bits 0:4 - reg_core0_rwble_nmi_map"]
    #[inline(always)]
    pub fn rwble_nmi_map(&self) -> RwbleNmiMapR {
        RwbleNmiMapR::new((self.bits & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:4 - reg_core0_rwble_nmi_map"]
    #[inline(always)]
    pub fn rwble_nmi_map(&mut self) -> RwbleNmiMapW<'_, RwbleNmiMapSpec> {
        RwbleNmiMapW::new(self, 0)
    }
}
#[doc = "rwble_nmi intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`rwble_nmi_map::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rwble_nmi_map::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RwbleNmiMapSpec;
impl crate::RegisterSpec for RwbleNmiMapSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rwble_nmi_map::R`](R) reader structure"]
impl crate::Readable for RwbleNmiMapSpec {}
#[doc = "`write(|w| ..)` method takes [`rwble_nmi_map::W`](W) writer structure"]
impl crate::Writable for RwbleNmiMapSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets RWBLE_NMI_MAP to value 0"]
impl crate::Resettable for RwbleNmiMapSpec {}
