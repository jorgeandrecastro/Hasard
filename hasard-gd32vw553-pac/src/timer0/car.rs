#[doc = "Register `car` reader"]
pub type R = crate::R<CarSpec>;
#[doc = "Register `car` writer"]
pub type W = crate::W<CarSpec>;
#[doc = "Field `carl16` reader - < 16 bit counter auto reload value"]
pub type Carl16R = crate::FieldReader<u16>;
#[doc = "Field `carl16` writer - < 16 bit counter auto reload value"]
pub type Carl16W<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
impl R {
    #[doc = "Bits 0:15 - < 16 bit counter auto reload value"]
    #[inline(always)]
    pub fn carl16(&self) -> Carl16R {
        Carl16R::new((self.bits & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15 - < 16 bit counter auto reload value"]
    #[inline(always)]
    pub fn carl16(&mut self) -> Carl16W<'_, CarSpec> {
        Carl16W::new(self, 0)
    }
}
#[doc = "< TIMER counter auto reload register\n\nYou can [`read`](crate::Reg::read) this register and get [`car::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`car::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CarSpec;
impl crate::RegisterSpec for CarSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`car::R`](R) reader structure"]
impl crate::Readable for CarSpec {}
#[doc = "`write(|w| ..)` method takes [`car::W`](W) writer structure"]
impl crate::Writable for CarSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets car to value 0"]
impl crate::Resettable for CarSpec {}
