#[doc = "Register `iv0h` reader"]
pub type R = crate::R<Iv0hSpec>;
#[doc = "Register `iv0h` writer"]
pub type W = crate::W<Iv0hSpec>;
#[doc = "Field `ivxh` reader - < the initialization vector for des, tdes, aes"]
pub type IvxhR = crate::FieldReader<u32>;
#[doc = "Field `ivxh` writer - < the initialization vector for des, tdes, aes"]
pub type IvxhW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - < the initialization vector for des, tdes, aes"]
    #[inline(always)]
    pub fn ivxh(&self) -> IvxhR {
        IvxhR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - < the initialization vector for des, tdes, aes"]
    #[inline(always)]
    pub fn ivxh(&mut self) -> IvxhW<'_, Iv0hSpec> {
        IvxhW::new(self, 0)
    }
}
#[doc = "< initial vector 0 high register\n\nYou can [`read`](crate::Reg::read) this register and get [`iv0h::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`iv0h::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Iv0hSpec;
impl crate::RegisterSpec for Iv0hSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`iv0h::R`](R) reader structure"]
impl crate::Readable for Iv0hSpec {}
#[doc = "`write(|w| ..)` method takes [`iv0h::W`](W) writer structure"]
impl crate::Writable for Iv0hSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets iv0h to value 0"]
impl crate::Resettable for Iv0hSpec {}
