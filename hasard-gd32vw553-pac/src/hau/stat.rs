#[doc = "Register `stat` reader"]
pub type R = crate::R<StatSpec>;
#[doc = "Register `stat` writer"]
pub type W = crate::W<StatSpec>;
#[doc = "Field `dif` reader - < data input interrupt flag"]
pub type DifR = crate::BitReader;
#[doc = "Field `dif` writer - < data input interrupt flag"]
pub type DifW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ccf` reader - < digest calculation completion interrupt flag"]
pub type CcfR = crate::BitReader;
#[doc = "Field `ccf` writer - < digest calculation completion interrupt flag"]
pub type CcfW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `dmas` reader - < DMA status"]
pub type DmasR = crate::BitReader;
#[doc = "Field `dmas` writer - < DMA status"]
pub type DmasW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `busy` reader - < busy bit"]
pub type BusyR = crate::BitReader;
#[doc = "Field `busy` writer - < busy bit"]
pub type BusyW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - < data input interrupt flag"]
    #[inline(always)]
    pub fn dif(&self) -> DifR {
        DifR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - < digest calculation completion interrupt flag"]
    #[inline(always)]
    pub fn ccf(&self) -> CcfR {
        CcfR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - < DMA status"]
    #[inline(always)]
    pub fn dmas(&self) -> DmasR {
        DmasR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - < busy bit"]
    #[inline(always)]
    pub fn busy(&self) -> BusyR {
        BusyR::new(((self.bits >> 3) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - < data input interrupt flag"]
    #[inline(always)]
    pub fn dif(&mut self) -> DifW<'_, StatSpec> {
        DifW::new(self, 0)
    }
    #[doc = "Bit 1 - < digest calculation completion interrupt flag"]
    #[inline(always)]
    pub fn ccf(&mut self) -> CcfW<'_, StatSpec> {
        CcfW::new(self, 1)
    }
    #[doc = "Bit 2 - < DMA status"]
    #[inline(always)]
    pub fn dmas(&mut self) -> DmasW<'_, StatSpec> {
        DmasW::new(self, 2)
    }
    #[doc = "Bit 3 - < busy bit"]
    #[inline(always)]
    pub fn busy(&mut self) -> BusyW<'_, StatSpec> {
        BusyW::new(self, 3)
    }
}
#[doc = "< status and interrupt flag register\n\nYou can [`read`](crate::Reg::read) this register and get [`stat::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`stat::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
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
