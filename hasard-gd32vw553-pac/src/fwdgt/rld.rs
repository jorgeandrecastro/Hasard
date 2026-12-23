#[doc = "Register `rld` reader"]
pub type R = crate::R<RldSpec>;
#[doc = "Register `rld` writer"]
pub type W = crate::W<RldSpec>;
#[doc = "Field `rld` reader - < FWDGT counter reload value"]
pub type RldR = crate::FieldReader<u16>;
#[doc = "Field `rld` writer - < FWDGT counter reload value"]
pub type RldW<'a, REG> = crate::FieldWriter<'a, REG, 12, u16>;
impl R {
    #[doc = "Bits 0:11 - < FWDGT counter reload value"]
    #[inline(always)]
    pub fn rld(&self) -> RldR {
        RldR::new((self.bits & 0x0fff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:11 - < FWDGT counter reload value"]
    #[inline(always)]
    pub fn rld(&mut self) -> RldW<'_, RldSpec> {
        RldW::new(self, 0)
    }
}
#[doc = "< FWDGT reload register\n\nYou can [`read`](crate::Reg::read) this register and get [`rld::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rld::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RldSpec;
impl crate::RegisterSpec for RldSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rld::R`](R) reader structure"]
impl crate::Readable for RldSpec {}
#[doc = "`write(|w| ..)` method takes [`rld::W`](W) writer structure"]
impl crate::Writable for RldSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets rld to value 0"]
impl crate::Resettable for RldSpec {}
