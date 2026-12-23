#[doc = "Register `stat` reader"]
pub type R = crate::R<StatSpec>;
#[doc = "Register `stat` writer"]
pub type W = crate::W<StatSpec>;
#[doc = "Field `drdy` reader - < random data ready status bit"]
pub type DrdyR = crate::BitReader;
#[doc = "Field `drdy` writer - < random data ready status bit"]
pub type DrdyW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `cecs` reader - < clock error current status"]
pub type CecsR = crate::BitReader;
#[doc = "Field `cecs` writer - < clock error current status"]
pub type CecsW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `secs` reader - < seed error current status"]
pub type SecsR = crate::BitReader;
#[doc = "Field `secs` writer - < seed error current status"]
pub type SecsW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ceif` reader - < clock error interrupt flag"]
pub type CeifR = crate::BitReader;
#[doc = "Field `ceif` writer - < clock error interrupt flag"]
pub type CeifW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `seif` reader - < seed error interrupt flag"]
pub type SeifR = crate::BitReader;
#[doc = "Field `seif` writer - < seed error interrupt flag"]
pub type SeifW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - < random data ready status bit"]
    #[inline(always)]
    pub fn drdy(&self) -> DrdyR {
        DrdyR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - < clock error current status"]
    #[inline(always)]
    pub fn cecs(&self) -> CecsR {
        CecsR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - < seed error current status"]
    #[inline(always)]
    pub fn secs(&self) -> SecsR {
        SecsR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 5 - < clock error interrupt flag"]
    #[inline(always)]
    pub fn ceif(&self) -> CeifR {
        CeifR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - < seed error interrupt flag"]
    #[inline(always)]
    pub fn seif(&self) -> SeifR {
        SeifR::new(((self.bits >> 6) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - < random data ready status bit"]
    #[inline(always)]
    pub fn drdy(&mut self) -> DrdyW<'_, StatSpec> {
        DrdyW::new(self, 0)
    }
    #[doc = "Bit 1 - < clock error current status"]
    #[inline(always)]
    pub fn cecs(&mut self) -> CecsW<'_, StatSpec> {
        CecsW::new(self, 1)
    }
    #[doc = "Bit 2 - < seed error current status"]
    #[inline(always)]
    pub fn secs(&mut self) -> SecsW<'_, StatSpec> {
        SecsW::new(self, 2)
    }
    #[doc = "Bit 5 - < clock error interrupt flag"]
    #[inline(always)]
    pub fn ceif(&mut self) -> CeifW<'_, StatSpec> {
        CeifW::new(self, 5)
    }
    #[doc = "Bit 6 - < seed error interrupt flag"]
    #[inline(always)]
    pub fn seif(&mut self) -> SeifW<'_, StatSpec> {
        SeifW::new(self, 6)
    }
}
#[doc = "< status register\n\nYou can [`read`](crate::Reg::read) this register and get [`stat::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`stat::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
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
