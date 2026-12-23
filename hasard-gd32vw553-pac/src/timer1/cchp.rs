#[doc = "Register `cchp` reader"]
pub type R = crate::R<CchpSpec>;
#[doc = "Register `cchp` writer"]
pub type W = crate::W<CchpSpec>;
#[doc = "Field `dtcfg` reader - < dead time configuration"]
pub type DtcfgR = crate::FieldReader;
#[doc = "Field `dtcfg` writer - < dead time configuration"]
pub type DtcfgW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `prot` reader - < complementary register protect control"]
pub type ProtR = crate::FieldReader;
#[doc = "Field `prot` writer - < complementary register protect control"]
pub type ProtW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `ios` reader - < idle mode off-state configuration"]
pub type IosR = crate::BitReader;
#[doc = "Field `ios` writer - < idle mode off-state configuration"]
pub type IosW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ros` reader - < run mode off-state configuration"]
pub type RosR = crate::BitReader;
#[doc = "Field `ros` writer - < run mode off-state configuration"]
pub type RosW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `brken` reader - < break enable"]
pub type BrkenR = crate::BitReader;
#[doc = "Field `brken` writer - < break enable"]
pub type BrkenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `brkp` reader - < break polarity"]
pub type BrkpR = crate::BitReader;
#[doc = "Field `brkp` writer - < break polarity"]
pub type BrkpW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `oaen` reader - < output automatic enable"]
pub type OaenR = crate::BitReader;
#[doc = "Field `oaen` writer - < output automatic enable"]
pub type OaenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `poen` reader - < primary output enable"]
pub type PoenR = crate::BitReader;
#[doc = "Field `poen` writer - < primary output enable"]
pub type PoenW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:7 - < dead time configuration"]
    #[inline(always)]
    pub fn dtcfg(&self) -> DtcfgR {
        DtcfgR::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:9 - < complementary register protect control"]
    #[inline(always)]
    pub fn prot(&self) -> ProtR {
        ProtR::new(((self.bits >> 8) & 3) as u8)
    }
    #[doc = "Bit 10 - < idle mode off-state configuration"]
    #[inline(always)]
    pub fn ios(&self) -> IosR {
        IosR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - < run mode off-state configuration"]
    #[inline(always)]
    pub fn ros(&self) -> RosR {
        RosR::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - < break enable"]
    #[inline(always)]
    pub fn brken(&self) -> BrkenR {
        BrkenR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - < break polarity"]
    #[inline(always)]
    pub fn brkp(&self) -> BrkpR {
        BrkpR::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - < output automatic enable"]
    #[inline(always)]
    pub fn oaen(&self) -> OaenR {
        OaenR::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - < primary output enable"]
    #[inline(always)]
    pub fn poen(&self) -> PoenR {
        PoenR::new(((self.bits >> 15) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:7 - < dead time configuration"]
    #[inline(always)]
    pub fn dtcfg(&mut self) -> DtcfgW<'_, CchpSpec> {
        DtcfgW::new(self, 0)
    }
    #[doc = "Bits 8:9 - < complementary register protect control"]
    #[inline(always)]
    pub fn prot(&mut self) -> ProtW<'_, CchpSpec> {
        ProtW::new(self, 8)
    }
    #[doc = "Bit 10 - < idle mode off-state configuration"]
    #[inline(always)]
    pub fn ios(&mut self) -> IosW<'_, CchpSpec> {
        IosW::new(self, 10)
    }
    #[doc = "Bit 11 - < run mode off-state configuration"]
    #[inline(always)]
    pub fn ros(&mut self) -> RosW<'_, CchpSpec> {
        RosW::new(self, 11)
    }
    #[doc = "Bit 12 - < break enable"]
    #[inline(always)]
    pub fn brken(&mut self) -> BrkenW<'_, CchpSpec> {
        BrkenW::new(self, 12)
    }
    #[doc = "Bit 13 - < break polarity"]
    #[inline(always)]
    pub fn brkp(&mut self) -> BrkpW<'_, CchpSpec> {
        BrkpW::new(self, 13)
    }
    #[doc = "Bit 14 - < output automatic enable"]
    #[inline(always)]
    pub fn oaen(&mut self) -> OaenW<'_, CchpSpec> {
        OaenW::new(self, 14)
    }
    #[doc = "Bit 15 - < primary output enable"]
    #[inline(always)]
    pub fn poen(&mut self) -> PoenW<'_, CchpSpec> {
        PoenW::new(self, 15)
    }
}
#[doc = "< TIMER complementary channel protection register\n\nYou can [`read`](crate::Reg::read) this register and get [`cchp::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cchp::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CchpSpec;
impl crate::RegisterSpec for CchpSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cchp::R`](R) reader structure"]
impl crate::Readable for CchpSpec {}
#[doc = "`write(|w| ..)` method takes [`cchp::W`](W) writer structure"]
impl crate::Writable for CchpSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets cchp to value 0"]
impl crate::Resettable for CchpSpec {}
