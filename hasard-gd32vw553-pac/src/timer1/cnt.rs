#[doc = "Register `cnt` reader"]
pub type R = crate::R<CntSpec>;
#[doc = "Register `cnt` writer"]
pub type W = crate::W<CntSpec>;
#[doc = "Field `cnt32` reader - < 16 bit timer counter"]
pub type Cnt32R = crate::FieldReader<u32>;
#[doc = "Field `cnt32` writer - < 16 bit timer counter"]
pub type Cnt32W<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - < 16 bit timer counter"]
    #[inline(always)]
    pub fn cnt32(&self) -> Cnt32R {
        Cnt32R::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - < 16 bit timer counter"]
    #[inline(always)]
    pub fn cnt32(&mut self) -> Cnt32W<'_, CntSpec> {
        Cnt32W::new(self, 0)
    }
}
#[doc = "< TIMER counter register\n\nYou can [`read`](crate::Reg::read) this register and get [`cnt::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cnt::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CntSpec;
impl crate::RegisterSpec for CntSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cnt::R`](R) reader structure"]
impl crate::Readable for CntSpec {}
#[doc = "`write(|w| ..)` method takes [`cnt::W`](W) writer structure"]
impl crate::Writable for CntSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets cnt to value 0"]
impl crate::Resettable for CntSpec {}
