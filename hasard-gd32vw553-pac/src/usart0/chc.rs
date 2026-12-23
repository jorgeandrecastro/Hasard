#[doc = "Register `chc` reader"]
pub type R = crate::R<ChcSpec>;
#[doc = "Register `chc` writer"]
pub type W = crate::W<ChcSpec>;
#[doc = "Field `hcm` reader - < hardware flow control coherence mode"]
pub type HcmR = crate::BitReader;
#[doc = "Field `hcm` writer - < hardware flow control coherence mode"]
pub type HcmW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `eperr` reader - < early parity error flag"]
pub type EperrR = crate::BitReader;
#[doc = "Field `eperr` writer - < early parity error flag"]
pub type EperrW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - < hardware flow control coherence mode"]
    #[inline(always)]
    pub fn hcm(&self) -> HcmR {
        HcmR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 8 - < early parity error flag"]
    #[inline(always)]
    pub fn eperr(&self) -> EperrR {
        EperrR::new(((self.bits >> 8) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - < hardware flow control coherence mode"]
    #[inline(always)]
    pub fn hcm(&mut self) -> HcmW<'_, ChcSpec> {
        HcmW::new(self, 0)
    }
    #[doc = "Bit 8 - < early parity error flag"]
    #[inline(always)]
    pub fn eperr(&mut self) -> EperrW<'_, ChcSpec> {
        EperrW::new(self, 8)
    }
}
#[doc = "< USART coherence control register\n\nYou can [`read`](crate::Reg::read) this register and get [`chc::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`chc::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ChcSpec;
impl crate::RegisterSpec for ChcSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`chc::R`](R) reader structure"]
impl crate::Readable for ChcSpec {}
#[doc = "`write(|w| ..)` method takes [`chc::W`](W) writer structure"]
impl crate::Writable for ChcSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets chc to value 0"]
impl crate::Resettable for ChcSpec {}
