#[doc = "Register `stat` reader"]
pub type R = crate::R<StatSpec>;
#[doc = "Register `stat` writer"]
pub type W = crate::W<StatSpec>;
#[doc = "Field `busy` reader - < busy flag"]
pub type BusyR = crate::BitReader;
#[doc = "Field `busy` writer - < busy flag"]
pub type BusyW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `endf` reader - < end of PKCAU operation"]
pub type EndfR = crate::BitReader;
#[doc = "Field `endf` writer - < end of PKCAU operation"]
pub type EndfW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ramerr` reader - < PKCAU RAM error"]
pub type RamerrR = crate::BitReader;
#[doc = "Field `ramerr` writer - < PKCAU RAM error"]
pub type RamerrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `addrerr` reader - < address error"]
pub type AddrerrR = crate::BitReader;
#[doc = "Field `addrerr` writer - < address error"]
pub type AddrerrW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 16 - < busy flag"]
    #[inline(always)]
    pub fn busy(&self) -> BusyR {
        BusyR::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - < end of PKCAU operation"]
    #[inline(always)]
    pub fn endf(&self) -> EndfR {
        EndfR::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 19 - < PKCAU RAM error"]
    #[inline(always)]
    pub fn ramerr(&self) -> RamerrR {
        RamerrR::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - < address error"]
    #[inline(always)]
    pub fn addrerr(&self) -> AddrerrR {
        AddrerrR::new(((self.bits >> 20) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 16 - < busy flag"]
    #[inline(always)]
    pub fn busy(&mut self) -> BusyW<'_, StatSpec> {
        BusyW::new(self, 16)
    }
    #[doc = "Bit 17 - < end of PKCAU operation"]
    #[inline(always)]
    pub fn endf(&mut self) -> EndfW<'_, StatSpec> {
        EndfW::new(self, 17)
    }
    #[doc = "Bit 19 - < PKCAU RAM error"]
    #[inline(always)]
    pub fn ramerr(&mut self) -> RamerrW<'_, StatSpec> {
        RamerrW::new(self, 19)
    }
    #[doc = "Bit 20 - < address error"]
    #[inline(always)]
    pub fn addrerr(&mut self) -> AddrerrW<'_, StatSpec> {
        AddrerrW::new(self, 20)
    }
}
#[doc = "< PKCAU status register\n\nYou can [`read`](crate::Reg::read) this register and get [`stat::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`stat::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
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
