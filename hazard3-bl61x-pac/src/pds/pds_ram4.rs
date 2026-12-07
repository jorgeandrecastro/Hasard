#[doc = "Register `pds_ram4` reader"]
pub type R = crate::R<PdsRam4Spec>;
#[doc = "Register `pds_ram4` writer"]
pub type W = crate::W<PdsRam4Spec>;
#[doc = "Field `cr_ocram_slp` reader - "]
pub type CrOcramSlpR = crate::FieldReader<u32>;
#[doc = "Field `cr_ocram_slp` writer - "]
pub type CrOcramSlpW<'a, REG> = crate::FieldWriter<'a, REG, 20, u32>;
impl R {
    #[doc = "Bits 0:19"]
    #[inline(always)]
    pub fn cr_ocram_slp(&self) -> CrOcramSlpR {
        CrOcramSlpR::new(self.bits & 0x000f_ffff)
    }
}
impl W {
    #[doc = "Bits 0:19"]
    #[inline(always)]
    pub fn cr_ocram_slp(&mut self) -> CrOcramSlpW<'_, PdsRam4Spec> {
        CrOcramSlpW::new(self, 0)
    }
}
#[doc = "PDS_RAM4 register\n\nYou can [`read`](crate::Reg::read) this register and get [`pds_ram4::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pds_ram4::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PdsRam4Spec;
impl crate::RegisterSpec for PdsRam4Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pds_ram4::R`](R) reader structure"]
impl crate::Readable for PdsRam4Spec {}
#[doc = "`write(|w| ..)` method takes [`pds_ram4::W`](W) writer structure"]
impl crate::Writable for PdsRam4Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets pds_ram4 to value 0"]
impl crate::Resettable for PdsRam4Spec {}
