#[doc = "Register `pds_ram3` reader"]
pub type R = crate::R<PdsRam3Spec>;
#[doc = "Register `pds_ram3` writer"]
pub type W = crate::W<PdsRam3Spec>;
#[doc = "Field `cr_ocram_ret` reader - "]
pub type CrOcramRetR = crate::FieldReader<u32>;
#[doc = "Field `cr_ocram_ret` writer - "]
pub type CrOcramRetW<'a, REG> = crate::FieldWriter<'a, REG, 20, u32>;
impl R {
    #[doc = "Bits 0:19"]
    #[inline(always)]
    pub fn cr_ocram_ret(&self) -> CrOcramRetR {
        CrOcramRetR::new(self.bits & 0x000f_ffff)
    }
}
impl W {
    #[doc = "Bits 0:19"]
    #[inline(always)]
    pub fn cr_ocram_ret(&mut self) -> CrOcramRetW<'_, PdsRam3Spec> {
        CrOcramRetW::new(self, 0)
    }
}
#[doc = "PDS_RAM3 register\n\nYou can [`read`](crate::Reg::read) this register and get [`pds_ram3::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pds_ram3::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PdsRam3Spec;
impl crate::RegisterSpec for PdsRam3Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pds_ram3::R`](R) reader structure"]
impl crate::Readable for PdsRam3Spec {}
#[doc = "`write(|w| ..)` method takes [`pds_ram3::W`](W) writer structure"]
impl crate::Writable for PdsRam3Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets pds_ram3 to value 0"]
impl crate::Resettable for PdsRam3Spec {}
