#[doc = "Register `ofvr` reader"]
pub type R = crate::R<OfvrSpec>;
#[doc = "Register `ofvr` writer"]
pub type W = crate::W<OfvrSpec>;
#[doc = "Field `of_value` reader - < offset value"]
pub type OfValueR = crate::FieldReader<u16>;
#[doc = "Field `of_value` writer - < offset value"]
pub type OfValueW<'a, REG> = crate::FieldWriter<'a, REG, 13, u16>;
impl R {
    #[doc = "Bits 0:12 - < offset value"]
    #[inline(always)]
    pub fn of_value(&self) -> OfValueR {
        OfValueR::new((self.bits & 0x1fff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:12 - < offset value"]
    #[inline(always)]
    pub fn of_value(&mut self) -> OfValueW<'_, OfvrSpec> {
        OfValueW::new(self, 0)
    }
}
#[doc = "< FMC offset value register\n\nYou can [`read`](crate::Reg::read) this register and get [`ofvr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ofvr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct OfvrSpec;
impl crate::RegisterSpec for OfvrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ofvr::R`](R) reader structure"]
impl crate::Readable for OfvrSpec {}
#[doc = "`write(|w| ..)` method takes [`ofvr::W`](W) writer structure"]
impl crate::Writable for OfvrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ofvr to value 0"]
impl crate::Resettable for OfvrSpec {}
