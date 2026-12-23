#[doc = "Register `iv0l` reader"]
pub type R = crate::R<Iv0lSpec>;
#[doc = "Register `iv0l` writer"]
pub type W = crate::W<Iv0lSpec>;
#[doc = "Field `ivxl` reader - < the initialization vector for des, tdes, aes"]
pub type IvxlR = crate::FieldReader<u32>;
#[doc = "Field `ivxl` writer - < the initialization vector for des, tdes, aes"]
pub type IvxlW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - < the initialization vector for des, tdes, aes"]
    #[inline(always)]
    pub fn ivxl(&self) -> IvxlR {
        IvxlR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - < the initialization vector for des, tdes, aes"]
    #[inline(always)]
    pub fn ivxl(&mut self) -> IvxlW<'_, Iv0lSpec> {
        IvxlW::new(self, 0)
    }
}
#[doc = "< initial vector 0 low register\n\nYou can [`read`](crate::Reg::read) this register and get [`iv0l::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`iv0l::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Iv0lSpec;
impl crate::RegisterSpec for Iv0lSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`iv0l::R`](R) reader structure"]
impl crate::Readable for Iv0lSpec {}
#[doc = "`write(|w| ..)` method takes [`iv0l::W`](W) writer structure"]
impl crate::Writable for Iv0lSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets iv0l to value 0"]
impl crate::Resettable for Iv0lSpec {}
