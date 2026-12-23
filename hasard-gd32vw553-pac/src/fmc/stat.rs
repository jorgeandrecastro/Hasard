#[doc = "Register `stat` reader"]
pub type R = crate::R<StatSpec>;
#[doc = "Register `stat` writer"]
pub type W = crate::W<StatSpec>;
#[doc = "Field `busy` reader - < flash busy flag"]
pub type BusyR = crate::BitReader;
#[doc = "Field `busy` writer - < flash busy flag"]
pub type BusyW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `wperr` reader - < erase/program protection error flag"]
pub type WperrR = crate::BitReader;
#[doc = "Field `wperr` writer - < erase/program protection error flag"]
pub type WperrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `endf` reader - < end of operation flag"]
pub type EndfR = crate::BitReader;
#[doc = "Field `endf` writer - < end of operation flag"]
pub type EndfW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - < flash busy flag"]
    #[inline(always)]
    pub fn busy(&self) -> BusyR {
        BusyR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 4 - < erase/program protection error flag"]
    #[inline(always)]
    pub fn wperr(&self) -> WperrR {
        WperrR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - < end of operation flag"]
    #[inline(always)]
    pub fn endf(&self) -> EndfR {
        EndfR::new(((self.bits >> 5) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - < flash busy flag"]
    #[inline(always)]
    pub fn busy(&mut self) -> BusyW<'_, StatSpec> {
        BusyW::new(self, 0)
    }
    #[doc = "Bit 4 - < erase/program protection error flag"]
    #[inline(always)]
    pub fn wperr(&mut self) -> WperrW<'_, StatSpec> {
        WperrW::new(self, 4)
    }
    #[doc = "Bit 5 - < end of operation flag"]
    #[inline(always)]
    pub fn endf(&mut self) -> EndfW<'_, StatSpec> {
        EndfW::new(self, 5)
    }
}
#[doc = "< FMC status register\n\nYou can [`read`](crate::Reg::read) this register and get [`stat::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`stat::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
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
