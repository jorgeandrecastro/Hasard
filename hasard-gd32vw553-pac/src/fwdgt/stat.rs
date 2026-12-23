#[doc = "Register `stat` reader"]
pub type R = crate::R<StatSpec>;
#[doc = "Register `stat` writer"]
pub type W = crate::W<StatSpec>;
#[doc = "Field `pud` reader - < FWDGT prescaler divider value update"]
pub type PudR = crate::BitReader;
#[doc = "Field `pud` writer - < FWDGT prescaler divider value update"]
pub type PudW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `rud` reader - < FWDGT counter reload value update"]
pub type RudR = crate::BitReader;
#[doc = "Field `rud` writer - < FWDGT counter reload value update"]
pub type RudW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - < FWDGT prescaler divider value update"]
    #[inline(always)]
    pub fn pud(&self) -> PudR {
        PudR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - < FWDGT counter reload value update"]
    #[inline(always)]
    pub fn rud(&self) -> RudR {
        RudR::new(((self.bits >> 1) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - < FWDGT prescaler divider value update"]
    #[inline(always)]
    pub fn pud(&mut self) -> PudW<'_, StatSpec> {
        PudW::new(self, 0)
    }
    #[doc = "Bit 1 - < FWDGT counter reload value update"]
    #[inline(always)]
    pub fn rud(&mut self) -> RudW<'_, StatSpec> {
        RudW::new(self, 1)
    }
}
#[doc = "< FWDGT status register\n\nYou can [`read`](crate::Reg::read) this register and get [`stat::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`stat::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct StatSpec;
impl crate::RegisterSpec for StatSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`stat::R`](R) reader structure"]
impl crate::Readable for StatSpec {}
#[doc = "`write(|w| ..)` method takes [`stat::W`](W) writer structure"]
impl crate::Writable for StatSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets stat to value 0"]
impl crate::Resettable for StatSpec {}
