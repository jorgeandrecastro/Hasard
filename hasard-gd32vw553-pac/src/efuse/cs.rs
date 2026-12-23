#[doc = "Register `cs` reader"]
pub type R = crate::R<CsSpec>;
#[doc = "Register `cs` writer"]
pub type W = crate::W<CsSpec>;
#[doc = "Field `efstr` reader - < start EFUSE operation"]
pub type EfstrR = crate::BitReader;
#[doc = "Field `efstr` writer - < start EFUSE operation"]
pub type EfstrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `efrw` reader - < selection of EFUSE operation"]
pub type EfrwR = crate::BitReader;
#[doc = "Field `efrw` writer - < selection of EFUSE operation"]
pub type EfrwW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pgif` reader - < programming operation completion flag"]
pub type PgifR = crate::BitReader;
#[doc = "Field `pgif` writer - < programming operation completion flag"]
pub type PgifW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `rdif` reader - < read operation completion flag"]
pub type RdifR = crate::BitReader;
#[doc = "Field `rdif` writer - < read operation completion flag"]
pub type RdifW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ovberif` reader - < overstep boundary error flag"]
pub type OvberifR = crate::BitReader;
#[doc = "Field `ovberif` writer - < overstep boundary error flag"]
pub type OvberifW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pgie` reader - < enable bit for programming operation completed interrupt"]
pub type PgieR = crate::BitReader;
#[doc = "Field `pgie` writer - < enable bit for programming operation completed interrupt"]
pub type PgieW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `rdie` reader - < enable bit for read operation completed interrupt"]
pub type RdieR = crate::BitReader;
#[doc = "Field `rdie` writer - < enable bit for read operation completed interrupt"]
pub type RdieW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ovberie` reader - < enable bit for overstep boundary error interrupt"]
pub type OvberieR = crate::BitReader;
#[doc = "Field `ovberie` writer - < enable bit for overstep boundary error interrupt"]
pub type OvberieW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pgic` reader - < clear bit for programming operation completed interrupt flag"]
pub type PgicR = crate::BitReader;
#[doc = "Field `pgic` writer - < clear bit for programming operation completed interrupt flag"]
pub type PgicW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `rdic` reader - < clear bit for read operation completed interrupt flag"]
pub type RdicR = crate::BitReader;
#[doc = "Field `rdic` writer - < clear bit for read operation completed interrupt flag"]
pub type RdicW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ovberic` reader - < clear bit for overstep boundary error interrupt flag"]
pub type OvbericR = crate::BitReader;
#[doc = "Field `ovberic` writer - < clear bit for overstep boundary error interrupt flag"]
pub type OvbericW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - < start EFUSE operation"]
    #[inline(always)]
    pub fn efstr(&self) -> EfstrR {
        EfstrR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - < selection of EFUSE operation"]
    #[inline(always)]
    pub fn efrw(&self) -> EfrwR {
        EfrwR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 16 - < programming operation completion flag"]
    #[inline(always)]
    pub fn pgif(&self) -> PgifR {
        PgifR::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - < read operation completion flag"]
    #[inline(always)]
    pub fn rdif(&self) -> RdifR {
        RdifR::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - < overstep boundary error flag"]
    #[inline(always)]
    pub fn ovberif(&self) -> OvberifR {
        OvberifR::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 20 - < enable bit for programming operation completed interrupt"]
    #[inline(always)]
    pub fn pgie(&self) -> PgieR {
        PgieR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - < enable bit for read operation completed interrupt"]
    #[inline(always)]
    pub fn rdie(&self) -> RdieR {
        RdieR::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - < enable bit for overstep boundary error interrupt"]
    #[inline(always)]
    pub fn ovberie(&self) -> OvberieR {
        OvberieR::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 24 - < clear bit for programming operation completed interrupt flag"]
    #[inline(always)]
    pub fn pgic(&self) -> PgicR {
        PgicR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - < clear bit for read operation completed interrupt flag"]
    #[inline(always)]
    pub fn rdic(&self) -> RdicR {
        RdicR::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - < clear bit for overstep boundary error interrupt flag"]
    #[inline(always)]
    pub fn ovberic(&self) -> OvbericR {
        OvbericR::new(((self.bits >> 26) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - < start EFUSE operation"]
    #[inline(always)]
    pub fn efstr(&mut self) -> EfstrW<'_, CsSpec> {
        EfstrW::new(self, 0)
    }
    #[doc = "Bit 1 - < selection of EFUSE operation"]
    #[inline(always)]
    pub fn efrw(&mut self) -> EfrwW<'_, CsSpec> {
        EfrwW::new(self, 1)
    }
    #[doc = "Bit 16 - < programming operation completion flag"]
    #[inline(always)]
    pub fn pgif(&mut self) -> PgifW<'_, CsSpec> {
        PgifW::new(self, 16)
    }
    #[doc = "Bit 17 - < read operation completion flag"]
    #[inline(always)]
    pub fn rdif(&mut self) -> RdifW<'_, CsSpec> {
        RdifW::new(self, 17)
    }
    #[doc = "Bit 18 - < overstep boundary error flag"]
    #[inline(always)]
    pub fn ovberif(&mut self) -> OvberifW<'_, CsSpec> {
        OvberifW::new(self, 18)
    }
    #[doc = "Bit 20 - < enable bit for programming operation completed interrupt"]
    #[inline(always)]
    pub fn pgie(&mut self) -> PgieW<'_, CsSpec> {
        PgieW::new(self, 20)
    }
    #[doc = "Bit 21 - < enable bit for read operation completed interrupt"]
    #[inline(always)]
    pub fn rdie(&mut self) -> RdieW<'_, CsSpec> {
        RdieW::new(self, 21)
    }
    #[doc = "Bit 22 - < enable bit for overstep boundary error interrupt"]
    #[inline(always)]
    pub fn ovberie(&mut self) -> OvberieW<'_, CsSpec> {
        OvberieW::new(self, 22)
    }
    #[doc = "Bit 24 - < clear bit for programming operation completed interrupt flag"]
    #[inline(always)]
    pub fn pgic(&mut self) -> PgicW<'_, CsSpec> {
        PgicW::new(self, 24)
    }
    #[doc = "Bit 25 - < clear bit for read operation completed interrupt flag"]
    #[inline(always)]
    pub fn rdic(&mut self) -> RdicW<'_, CsSpec> {
        RdicW::new(self, 25)
    }
    #[doc = "Bit 26 - < clear bit for overstep boundary error interrupt flag"]
    #[inline(always)]
    pub fn ovberic(&mut self) -> OvbericW<'_, CsSpec> {
        OvbericW::new(self, 26)
    }
}
#[doc = "< EFUSE control and status register\n\nYou can [`read`](crate::Reg::read) this register and get [`cs::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cs::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CsSpec;
impl crate::RegisterSpec for CsSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cs::R`](R) reader structure"]
impl crate::Readable for CsSpec {}
#[doc = "`write(|w| ..)` method takes [`cs::W`](W) writer structure"]
impl crate::Writable for CsSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets cs to value 0"]
impl crate::Resettable for CsSpec {}
