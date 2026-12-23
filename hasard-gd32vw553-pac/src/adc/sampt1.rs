#[doc = "Register `sampt1` reader"]
pub type R = crate::R<Sampt1Spec>;
#[doc = "Register `sampt1` writer"]
pub type W = crate::W<Sampt1Spec>;
#[doc = "Field `sptn` reader - < channel x sample time selection"]
pub type SptnR = crate::FieldReader;
#[doc = "Field `sptn` writer - < channel x sample time selection"]
pub type SptnW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
impl R {
    #[doc = "Bits 0:2 - < channel x sample time selection"]
    #[inline(always)]
    pub fn sptn(&self) -> SptnR {
        SptnR::new((self.bits & 7) as u8)
    }
}
impl W {
    #[doc = "Bits 0:2 - < channel x sample time selection"]
    #[inline(always)]
    pub fn sptn(&mut self) -> SptnW<'_, Sampt1Spec> {
        SptnW::new(self, 0)
    }
}
#[doc = "< ADC sampling time register 1\n\nYou can [`read`](crate::Reg::read) this register and get [`sampt1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`sampt1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Sampt1Spec;
impl crate::RegisterSpec for Sampt1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`sampt1::R`](R) reader structure"]
impl crate::Readable for Sampt1Spec {}
#[doc = "`write(|w| ..)` method takes [`sampt1::W`](W) writer structure"]
impl crate::Writable for Sampt1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets sampt1 to value 0"]
impl crate::Resettable for Sampt1Spec {}
