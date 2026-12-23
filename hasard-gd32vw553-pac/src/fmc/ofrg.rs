#[doc = "Register `ofrg` reader"]
pub type R = crate::R<OfrgSpec>;
#[doc = "Register `ofrg` writer"]
pub type W = crate::W<OfrgSpec>;
#[doc = "Field `of_spage` reader - < start page of offset region"]
pub type OfSpageR = crate::FieldReader<u16>;
#[doc = "Field `of_spage` writer - < start page of offset region"]
pub type OfSpageW<'a, REG> = crate::FieldWriter<'a, REG, 13, u16>;
#[doc = "Field `of_epage` reader - < end page of offset region"]
pub type OfEpageR = crate::FieldReader<u16>;
#[doc = "Field `of_epage` writer - < end page of offset region"]
pub type OfEpageW<'a, REG> = crate::FieldWriter<'a, REG, 13, u16>;
impl R {
    #[doc = "Bits 0:12 - < start page of offset region"]
    #[inline(always)]
    pub fn of_spage(&self) -> OfSpageR {
        OfSpageR::new((self.bits & 0x1fff) as u16)
    }
    #[doc = "Bits 16:28 - < end page of offset region"]
    #[inline(always)]
    pub fn of_epage(&self) -> OfEpageR {
        OfEpageR::new(((self.bits >> 16) & 0x1fff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:12 - < start page of offset region"]
    #[inline(always)]
    pub fn of_spage(&mut self) -> OfSpageW<'_, OfrgSpec> {
        OfSpageW::new(self, 0)
    }
    #[doc = "Bits 16:28 - < end page of offset region"]
    #[inline(always)]
    pub fn of_epage(&mut self) -> OfEpageW<'_, OfrgSpec> {
        OfEpageW::new(self, 16)
    }
}
#[doc = "< FMC offset region register\n\nYou can [`read`](crate::Reg::read) this register and get [`ofrg::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ofrg::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct OfrgSpec;
impl crate::RegisterSpec for OfrgSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ofrg::R`](R) reader structure"]
impl crate::Readable for OfrgSpec {}
#[doc = "`write(|w| ..)` method takes [`ofrg::W`](W) writer structure"]
impl crate::Writable for OfrgSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ofrg to value 0"]
impl crate::Resettable for OfrgSpec {}
