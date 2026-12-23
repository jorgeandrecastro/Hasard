#[doc = "Register `idata2` reader"]
pub type R = crate::R<Idata2Spec>;
#[doc = "Register `idata2` writer"]
pub type W = crate::W<Idata2Spec>;
#[doc = "Field `idatan` reader - < inserted channel x conversion data"]
pub type IdatanR = crate::FieldReader<u16>;
#[doc = "Field `idatan` writer - < inserted channel x conversion data"]
pub type IdatanW<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
impl R {
    #[doc = "Bits 0:15 - < inserted channel x conversion data"]
    #[inline(always)]
    pub fn idatan(&self) -> IdatanR {
        IdatanR::new((self.bits & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15 - < inserted channel x conversion data"]
    #[inline(always)]
    pub fn idatan(&mut self) -> IdatanW<'_, Idata2Spec> {
        IdatanW::new(self, 0)
    }
}
#[doc = "< ADC inserted data register 2\n\nYou can [`read`](crate::Reg::read) this register and get [`idata2::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`idata2::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Idata2Spec;
impl crate::RegisterSpec for Idata2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`idata2::R`](R) reader structure"]
impl crate::Readable for Idata2Spec {}
#[doc = "`write(|w| ..)` method takes [`idata2::W`](W) writer structure"]
impl crate::Writable for Idata2Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets idata2 to value 0"]
impl crate::Resettable for Idata2Spec {}
