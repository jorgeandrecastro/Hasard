#[doc = "Register `alte` reader"]
pub type R = crate::R<AlteSpec>;
#[doc = "Register `alte` writer"]
pub type W = crate::W<AlteSpec>;
#[doc = "Field `alte` reader - < optional data to be send to the flash memory"]
pub type AlteR = crate::FieldReader<u32>;
#[doc = "Field `alte` writer - < optional data to be send to the flash memory"]
pub type AlteW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - < optional data to be send to the flash memory"]
    #[inline(always)]
    pub fn alte(&self) -> AlteR {
        AlteR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - < optional data to be send to the flash memory"]
    #[inline(always)]
    pub fn alte(&mut self) -> AlteW<'_, AlteSpec> {
        AlteW::new(self, 0)
    }
}
#[doc = "< QSPI alternate bytes register\n\nYou can [`read`](crate::Reg::read) this register and get [`alte::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`alte::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct AlteSpec;
impl crate::RegisterSpec for AlteSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`alte::R`](R) reader structure"]
impl crate::Readable for AlteSpec {}
#[doc = "`write(|w| ..)` method takes [`alte::W`](W) writer structure"]
impl crate::Writable for AlteSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets alte to value 0"]
impl crate::Resettable for AlteSpec {}
