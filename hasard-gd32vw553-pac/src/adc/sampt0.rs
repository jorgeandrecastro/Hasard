#[doc = "Register `sampt0` reader"]
pub type R = crate::R<Sampt0Spec>;
#[doc = "Register `sampt0` writer"]
pub type W = crate::W<Sampt0Spec>;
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
    pub fn sptn(&mut self) -> SptnW<'_, Sampt0Spec> {
        SptnW::new(self, 0)
    }
}
#[doc = "< ADC sampling time register 0\n\nYou can [`read`](crate::Reg::read) this register and get [`sampt0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`sampt0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Sampt0Spec;
impl crate::RegisterSpec for Sampt0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`sampt0::R`](R) reader structure"]
impl crate::Readable for Sampt0Spec {}
#[doc = "`write(|w| ..)` method takes [`sampt0::W`](W) writer structure"]
impl crate::Writable for Sampt0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets sampt0 to value 0"]
impl crate::Resettable for Sampt0Spec {}
