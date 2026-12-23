#[doc = "Register `idata1` reader"]
pub type R = crate::R<Idata1Spec>;
#[doc = "Register `idata1` writer"]
pub type W = crate::W<Idata1Spec>;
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
    pub fn idatan(&mut self) -> IdatanW<'_, Idata1Spec> {
        IdatanW::new(self, 0)
    }
}
#[doc = "< ADC inserted data register 1\n\nYou can [`read`](crate::Reg::read) this register and get [`idata1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`idata1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Idata1Spec;
impl crate::RegisterSpec for Idata1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`idata1::R`](R) reader structure"]
impl crate::Readable for Idata1Spec {}
#[doc = "`write(|w| ..)` method takes [`idata1::W`](W) writer structure"]
impl crate::Writable for Idata1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets idata1 to value 0"]
impl crate::Resettable for Idata1Spec {}
