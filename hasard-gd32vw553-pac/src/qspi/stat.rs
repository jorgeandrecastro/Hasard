#[doc = "Register `stat` reader"]
pub type R = crate::R<StatSpec>;
#[doc = "Register `stat` writer"]
pub type W = crate::W<StatSpec>;
#[doc = "Field `terr` reader - < transfer error flag"]
pub type TerrR = crate::BitReader;
#[doc = "Field `terr` writer - < transfer error flag"]
pub type TerrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tc` reader - < transfer complete flag"]
pub type TcR = crate::BitReader;
#[doc = "Field `tc` writer - < transfer complete flag"]
pub type TcW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ft` reader - < fifo threshold flag"]
pub type FtR = crate::BitReader;
#[doc = "Field `ft` writer - < fifo threshold flag"]
pub type FtW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `rpmf` reader - < read polling match flag"]
pub type RpmfR = crate::BitReader;
#[doc = "Field `rpmf` writer - < read polling match flag"]
pub type RpmfW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tmout` reader - < timeout flag"]
pub type TmoutR = crate::BitReader;
#[doc = "Field `tmout` writer - < timeout flag"]
pub type TmoutW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `busy` reader - < busy flag"]
pub type BusyR = crate::BitReader;
#[doc = "Field `busy` writer - < busy flag"]
pub type BusyW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `fl` reader - < FIFO level"]
pub type FlR = crate::FieldReader;
#[doc = "Field `fl` writer - < FIFO level"]
pub type FlW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
impl R {
    #[doc = "Bit 0 - < transfer error flag"]
    #[inline(always)]
    pub fn terr(&self) -> TerrR {
        TerrR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - < transfer complete flag"]
    #[inline(always)]
    pub fn tc(&self) -> TcR {
        TcR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - < fifo threshold flag"]
    #[inline(always)]
    pub fn ft(&self) -> FtR {
        FtR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - < read polling match flag"]
    #[inline(always)]
    pub fn rpmf(&self) -> RpmfR {
        RpmfR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - < timeout flag"]
    #[inline(always)]
    pub fn tmout(&self) -> TmoutR {
        TmoutR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - < busy flag"]
    #[inline(always)]
    pub fn busy(&self) -> BusyR {
        BusyR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bits 8:12 - < FIFO level"]
    #[inline(always)]
    pub fn fl(&self) -> FlR {
        FlR::new(((self.bits >> 8) & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Bit 0 - < transfer error flag"]
    #[inline(always)]
    pub fn terr(&mut self) -> TerrW<'_, StatSpec> {
        TerrW::new(self, 0)
    }
    #[doc = "Bit 1 - < transfer complete flag"]
    #[inline(always)]
    pub fn tc(&mut self) -> TcW<'_, StatSpec> {
        TcW::new(self, 1)
    }
    #[doc = "Bit 2 - < fifo threshold flag"]
    #[inline(always)]
    pub fn ft(&mut self) -> FtW<'_, StatSpec> {
        FtW::new(self, 2)
    }
    #[doc = "Bit 3 - < read polling match flag"]
    #[inline(always)]
    pub fn rpmf(&mut self) -> RpmfW<'_, StatSpec> {
        RpmfW::new(self, 3)
    }
    #[doc = "Bit 4 - < timeout flag"]
    #[inline(always)]
    pub fn tmout(&mut self) -> TmoutW<'_, StatSpec> {
        TmoutW::new(self, 4)
    }
    #[doc = "Bit 5 - < busy flag"]
    #[inline(always)]
    pub fn busy(&mut self) -> BusyW<'_, StatSpec> {
        BusyW::new(self, 5)
    }
    #[doc = "Bits 8:12 - < FIFO level"]
    #[inline(always)]
    pub fn fl(&mut self) -> FlW<'_, StatSpec> {
        FlW::new(self, 8)
    }
}
#[doc = "< QSPI status register\n\nYou can [`read`](crate::Reg::read) this register and get [`stat::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`stat::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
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
