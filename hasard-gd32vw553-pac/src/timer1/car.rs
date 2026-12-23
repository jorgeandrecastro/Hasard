#[doc = "Register `car` reader"]
pub type R = crate::R<CarSpec>;
#[doc = "Register `car` writer"]
pub type W = crate::W<CarSpec>;
#[doc = "Field `carl32` reader - < 16 bit counter auto reload value"]
pub type Carl32R = crate::FieldReader<u32>;
#[doc = "Field `carl32` writer - < 16 bit counter auto reload value"]
pub type Carl32W<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - < 16 bit counter auto reload value"]
    #[inline(always)]
    pub fn carl32(&self) -> Carl32R {
        Carl32R::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - < 16 bit counter auto reload value"]
    #[inline(always)]
    pub fn carl32(&mut self) -> Carl32W<'_, CarSpec> {
        Carl32W::new(self, 0)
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
