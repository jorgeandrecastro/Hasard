#[doc = "Register `MAC_NMI_MAP` reader"]
pub type R = crate::R<MacNmiMapSpec>;
#[doc = "Register `MAC_NMI_MAP` writer"]
pub type W = crate::W<MacNmiMapSpec>;
#[doc = "Field `MAC_NMI_MAP` reader - reg_core0_mac_nmi_map"]
pub type MacNmiMapR = crate::FieldReader;
#[doc = "Field `MAC_NMI_MAP` writer - reg_core0_mac_nmi_map"]
pub type MacNmiMapW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
impl R {
    #[doc = "Bits 0:4 - reg_core0_mac_nmi_map"]
    #[inline(always)]
    pub fn mac_nmi_map(&self) -> MacNmiMapR {
        MacNmiMapR::new((self.bits & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:4 - reg_core0_mac_nmi_map"]
    #[inline(always)]
    pub fn mac_nmi_map(&mut self) -> MacNmiMapW<'_, MacNmiMapSpec> {
        MacNmiMapW::new(self, 0)
    }
}
#[doc = "mac nmi_intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`mac_nmi_map::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mac_nmi_map::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct MacNmiMapSpec;
impl crate::RegisterSpec for MacNmiMapSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mac_nmi_map::R`](R) reader structure"]
impl crate::Readable for MacNmiMapSpec {}
#[doc = "`write(|w| ..)` method takes [`mac_nmi_map::W`](W) writer structure"]
impl crate::Writable for MacNmiMapSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets MAC_NMI_MAP to value 0"]
impl crate::Resettable for MacNmiMapSpec {}
