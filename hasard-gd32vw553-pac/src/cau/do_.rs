#[doc = "Register `do` reader"]
pub type R = crate::R<DoSpec>;
#[doc = "Register `do` writer"]
pub type W = crate::W<DoSpec>;
#[doc = "Field `do` reader - < data output"]
pub type DoR = crate::FieldReader<u32>;
#[doc = "Field `do` writer - < data output"]
pub type DoW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - < data output"]
    #[inline(always)]
    pub fn do_(&self) -> DoR {
        DoR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - < data output"]
    #[inline(always)]
    pub fn do_(&mut self) -> DoW<'_, DoSpec> {
        DoW::new(self, 0)
    }
}
#[doc = "< data output register\n\nYou can [`read`](crate::Reg::read) this register and get [`do_::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`do_::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DoSpec;
impl crate::RegisterSpec for DoSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`do_::R`](R) reader structure"]
impl crate::Readable for DoSpec {}
#[doc = "`write(|w| ..)` method takes [`do_::W`](W) writer structure"]
impl crate::Writable for DoSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets do to value 0"]
impl crate::Resettable for DoSpec {}
