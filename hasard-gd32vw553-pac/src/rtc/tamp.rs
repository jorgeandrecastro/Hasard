#[doc = "Register `tamp` reader"]
pub type R = crate::R<TampSpec>;
#[doc = "Register `tamp` writer"]
pub type W = crate::W<TampSpec>;
#[doc = "Field `tp0en` reader - < tamper 0 detection enable"]
pub type Tp0enR = crate::BitReader;
#[doc = "Field `tp0en` writer - < tamper 0 detection enable"]
pub type Tp0enW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tp0eg` reader - < tamper 0 event trigger edge for RTC tamp 0 input"]
pub type Tp0egR = crate::BitReader;
#[doc = "Field `tp0eg` writer - < tamper 0 event trigger edge for RTC tamp 0 input"]
pub type Tp0egW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tpie` reader - < tamper detection interrupt enable"]
pub type TpieR = crate::BitReader;
#[doc = "Field `tpie` writer - < tamper detection interrupt enable"]
pub type TpieW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tp1en` reader - < tamper 1 detection enable"]
pub type Tp1enR = crate::BitReader;
#[doc = "Field `tp1en` writer - < tamper 1 detection enable"]
pub type Tp1enW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tp1eg` reader - < tamper 1 event trigger edge for RTC tamp 1 input"]
pub type Tp1egR = crate::BitReader;
#[doc = "Field `tp1eg` writer - < tamper 1 event trigger edge for RTC tamp 1 input"]
pub type Tp1egW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tpts` reader - < make tamper function used for timestamp function"]
pub type TptsR = crate::BitReader;
#[doc = "Field `tpts` writer - < make tamper function used for timestamp function"]
pub type TptsW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `freq` reader - < sample frequency of tamper event detection"]
pub type FreqR = crate::FieldReader;
#[doc = "Field `freq` writer - < sample frequency of tamper event detection"]
pub type FreqW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `flt` reader - < RTC tamp x filter count setting"]
pub type FltR = crate::FieldReader;
#[doc = "Field `flt` writer - < RTC tamp x filter count setting"]
pub type FltW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `prch` reader - < precharge duration time of RTC tamp x"]
pub type PrchR = crate::FieldReader;
#[doc = "Field `prch` writer - < precharge duration time of RTC tamp x"]
pub type PrchW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `dispu` reader - < RTC tamp x pull up disable bit"]
pub type DispuR = crate::BitReader;
#[doc = "Field `dispu` writer - < RTC tamp x pull up disable bit"]
pub type DispuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `aot` reader - < RTC_ALARM output Type"]
pub type AotR = crate::BitReader;
#[doc = "Field `aot` writer - < RTC_ALARM output Type"]
pub type AotW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tp0noer` reader - < tamper 0 event does not erase the backup registers"]
pub type Tp0noerR = crate::BitReader;
#[doc = "Field `tp0noer` writer - < tamper 0 event does not erase the backup registers"]
pub type Tp0noerW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tp1noer` reader - < tamper 1 event does not erase the backup registers"]
pub type Tp1noerR = crate::BitReader;
#[doc = "Field `tp1noer` writer - < tamper 1 event does not erase the backup registers"]
pub type Tp1noerW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `bkerase` reader - < software backup registers erase"]
pub type BkeraseR = crate::BitReader;
#[doc = "Field `bkerase` writer - < software backup registers erase"]
pub type BkeraseW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - < tamper 0 detection enable"]
    #[inline(always)]
    pub fn tp0en(&self) -> Tp0enR {
        Tp0enR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - < tamper 0 event trigger edge for RTC tamp 0 input"]
    #[inline(always)]
    pub fn tp0eg(&self) -> Tp0egR {
        Tp0egR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - < tamper detection interrupt enable"]
    #[inline(always)]
    pub fn tpie(&self) -> TpieR {
        TpieR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - < tamper 1 detection enable"]
    #[inline(always)]
    pub fn tp1en(&self) -> Tp1enR {
        Tp1enR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - < tamper 1 event trigger edge for RTC tamp 1 input"]
    #[inline(always)]
    pub fn tp1eg(&self) -> Tp1egR {
        Tp1egR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 7 - < make tamper function used for timestamp function"]
    #[inline(always)]
    pub fn tpts(&self) -> TptsR {
        TptsR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bits 8:10 - < sample frequency of tamper event detection"]
    #[inline(always)]
    pub fn freq(&self) -> FreqR {
        FreqR::new(((self.bits >> 8) & 7) as u8)
    }
    #[doc = "Bits 11:12 - < RTC tamp x filter count setting"]
    #[inline(always)]
    pub fn flt(&self) -> FltR {
        FltR::new(((self.bits >> 11) & 3) as u8)
    }
    #[doc = "Bits 13:14 - < precharge duration time of RTC tamp x"]
    #[inline(always)]
    pub fn prch(&self) -> PrchR {
        PrchR::new(((self.bits >> 13) & 3) as u8)
    }
    #[doc = "Bit 15 - < RTC tamp x pull up disable bit"]
    #[inline(always)]
    pub fn dispu(&self) -> DispuR {
        DispuR::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 18 - < RTC_ALARM output Type"]
    #[inline(always)]
    pub fn aot(&self) -> AotR {
        AotR::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - < tamper 0 event does not erase the backup registers"]
    #[inline(always)]
    pub fn tp0noer(&self) -> Tp0noerR {
        Tp0noerR::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - < tamper 1 event does not erase the backup registers"]
    #[inline(always)]
    pub fn tp1noer(&self) -> Tp1noerR {
        Tp1noerR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 31 - < software backup registers erase"]
    #[inline(always)]
    pub fn bkerase(&self) -> BkeraseR {
        BkeraseR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - < tamper 0 detection enable"]
    #[inline(always)]
    pub fn tp0en(&mut self) -> Tp0enW<'_, TampSpec> {
        Tp0enW::new(self, 0)
    }
    #[doc = "Bit 1 - < tamper 0 event trigger edge for RTC tamp 0 input"]
    #[inline(always)]
    pub fn tp0eg(&mut self) -> Tp0egW<'_, TampSpec> {
        Tp0egW::new(self, 1)
    }
    #[doc = "Bit 2 - < tamper detection interrupt enable"]
    #[inline(always)]
    pub fn tpie(&mut self) -> TpieW<'_, TampSpec> {
        TpieW::new(self, 2)
    }
    #[doc = "Bit 3 - < tamper 1 detection enable"]
    #[inline(always)]
    pub fn tp1en(&mut self) -> Tp1enW<'_, TampSpec> {
        Tp1enW::new(self, 3)
    }
    #[doc = "Bit 4 - < tamper 1 event trigger edge for RTC tamp 1 input"]
    #[inline(always)]
    pub fn tp1eg(&mut self) -> Tp1egW<'_, TampSpec> {
        Tp1egW::new(self, 4)
    }
    #[doc = "Bit 7 - < make tamper function used for timestamp function"]
    #[inline(always)]
    pub fn tpts(&mut self) -> TptsW<'_, TampSpec> {
        TptsW::new(self, 7)
    }
    #[doc = "Bits 8:10 - < sample frequency of tamper event detection"]
    #[inline(always)]
    pub fn freq(&mut self) -> FreqW<'_, TampSpec> {
        FreqW::new(self, 8)
    }
    #[doc = "Bits 11:12 - < RTC tamp x filter count setting"]
    #[inline(always)]
    pub fn flt(&mut self) -> FltW<'_, TampSpec> {
        FltW::new(self, 11)
    }
    #[doc = "Bits 13:14 - < precharge duration time of RTC tamp x"]
    #[inline(always)]
    pub fn prch(&mut self) -> PrchW<'_, TampSpec> {
        PrchW::new(self, 13)
    }
    #[doc = "Bit 15 - < RTC tamp x pull up disable bit"]
    #[inline(always)]
    pub fn dispu(&mut self) -> DispuW<'_, TampSpec> {
        DispuW::new(self, 15)
    }
    #[doc = "Bit 18 - < RTC_ALARM output Type"]
    #[inline(always)]
    pub fn aot(&mut self) -> AotW<'_, TampSpec> {
        AotW::new(self, 18)
    }
    #[doc = "Bit 19 - < tamper 0 event does not erase the backup registers"]
    #[inline(always)]
    pub fn tp0noer(&mut self) -> Tp0noerW<'_, TampSpec> {
        Tp0noerW::new(self, 19)
    }
    #[doc = "Bit 20 - < tamper 1 event does not erase the backup registers"]
    #[inline(always)]
    pub fn tp1noer(&mut self) -> Tp1noerW<'_, TampSpec> {
        Tp1noerW::new(self, 20)
    }
    #[doc = "Bit 31 - < software backup registers erase"]
    #[inline(always)]
    pub fn bkerase(&mut self) -> BkeraseW<'_, TampSpec> {
        BkeraseW::new(self, 31)
    }
}
#[doc = "< RTC tamper register\n\nYou can [`read`](crate::Reg::read) this register and get [`tamp::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tamp::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TampSpec;
impl crate::RegisterSpec for TampSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`tamp::R`](R) reader structure"]
impl crate::Readable for TampSpec {}
#[doc = "`write(|w| ..)` method takes [`tamp::W`](W) writer structure"]
impl crate::Writable for TampSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets tamp to value 0"]
impl crate::Resettable for TampSpec {}
