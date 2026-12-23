#[doc = "Register `iv1l` reader"]
pub type R = crate::R<Iv1lSpec>;
#[doc = "Register `iv1l` writer"]
pub type W = crate::W<Iv1lSpec>;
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
    pub fn ivxl(&mut self) -> IvxlW<'_, Iv1lSpec> {
        IvxlW::new(self, 0)
    }
}
#[doc = "< initial vector 1 low register\n\nYou can [`read`](crate::Reg::read) this register and get [`iv1l::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`iv1l::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Iv1lSpec;
impl crate::RegisterSpec for Iv1lSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`iv1l::R`](R) reader structure"]
impl crate::Readable for Iv1lSpec {}
#[doc = "`write(|w| ..)` method takes [`iv1l::W`](W) writer structure"]
impl crate::Writable for Iv1lSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets iv1l to value 0"]
impl crate::Resettable for Iv1lSpec {}
