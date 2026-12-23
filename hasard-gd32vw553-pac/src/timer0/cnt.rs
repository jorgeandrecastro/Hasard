#[doc = "Register `cnt` reader"]
pub type R = crate::R<CntSpec>;
#[doc = "Register `cnt` writer"]
pub type W = crate::W<CntSpec>;
#[doc = "Field `cnt16` reader - < 16 bit timer counter"]
pub type Cnt16R = crate::FieldReader<u16>;
#[doc = "Field `cnt16` writer - < 16 bit timer counter"]
pub type Cnt16W<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
impl R {
    #[doc = "Bits 0:15 - < 16 bit timer counter"]
    #[inline(always)]
    pub fn cnt16(&self) -> Cnt16R {
        Cnt16R::new((self.bits & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15 - < 16 bit timer counter"]
    #[inline(always)]
    pub fn cnt16(&mut self) -> Cnt16W<'_, CntSpec> {
        Cnt16W::new(self, 0)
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
