#[doc = "Register `ctl` reader"]
pub type R = crate::R<CtlSpec>;
#[doc = "Register `ctl` writer"]
pub type W = crate::W<CtlSpec>;
#[doc = "Field `irc16men` reader - < internal high speed oscillator enable"]
pub type Irc16menR = crate::BitReader;
#[doc = "Field `irc16men` writer - < internal high speed oscillator enable"]
pub type Irc16menW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `irc16mstb` reader - < IRC16M high speed internal oscillator stabilization flag"]
pub type Irc16mstbR = crate::BitReader;
#[doc = "Field `irc16mstb` writer - < IRC16M high speed internal oscillator stabilization flag"]
pub type Irc16mstbW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `irc16mrfon` reader - < differential signal of internal high speed oscillator to RF module enable"]
pub type Irc16mrfonR = crate::BitReader;
#[doc = "Field `irc16mrfon` writer - < differential signal of internal high speed oscillator to RF module enable"]
pub type Irc16mrfonW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `irc16madj` reader - < high speed internal oscillator clock trim adjust value"]
pub type Irc16madjR = crate::FieldReader;
#[doc = "Field `irc16madj` writer - < high speed internal oscillator clock trim adjust value"]
pub type Irc16madjW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Field `irc16mcalib` reader - < high speed internal oscillator calibration value register"]
pub type Irc16mcalibR = crate::FieldReader;
#[doc = "Field `irc16mcalib` writer - < high speed internal oscillator calibration value register"]
pub type Irc16mcalibW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `hxtalen` reader - < external high speed oscillator enable"]
pub type HxtalenR = crate::BitReader;
#[doc = "Field `hxtalen` writer - < external high speed oscillator enable"]
pub type HxtalenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `hxtalstb` reader - < external crystal oscillator clock stabilization flag"]
pub type HxtalstbR = crate::BitReader;
#[doc = "Field `hxtalstb` writer - < external crystal oscillator clock stabilization flag"]
pub type HxtalstbW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `hxtalbps` reader - < external crystal oscillator clock bypass mode enable"]
pub type HxtalbpsR = crate::BitReader;
#[doc = "Field `hxtalbps` writer - < external crystal oscillator clock bypass mode enable"]
pub type HxtalbpsW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `plldigpu` reader - < PLLDIG power up"]
pub type PlldigpuR = crate::BitReader;
#[doc = "Field `plldigpu` writer - < PLLDIG power up"]
pub type PlldigpuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `plldigen` reader - < PLLDIG enable"]
pub type PlldigenR = crate::BitReader;
#[doc = "Field `plldigen` writer - < PLLDIG enable"]
pub type PlldigenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `rfckmen` reader - < HXTAL clock monitor enable"]
pub type RfckmenR = crate::BitReader;
#[doc = "Field `rfckmen` writer - < HXTAL clock monitor enable"]
pub type RfckmenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `plldigstb` reader - < PLLDIG clock stabilization flag"]
pub type PlldigstbR = crate::BitReader;
#[doc = "Field `plldigstb` writer - < PLLDIG clock stabilization flag"]
pub type PlldigstbW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `hxtalpu` reader - < high speed crystal oscillator (HXTAL) power up"]
pub type HxtalpuR = crate::BitReader;
#[doc = "Field `hxtalpu` writer - < high speed crystal oscillator (HXTAL) power up"]
pub type HxtalpuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `hxtalready` reader - < high speed crystal oscillator ready set by software"]
pub type HxtalreadyR = crate::BitReader;
#[doc = "Field `hxtalready` writer - < high speed crystal oscillator ready set by software"]
pub type HxtalreadyW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - < internal high speed oscillator enable"]
    #[inline(always)]
    pub fn irc16men(&self) -> Irc16menR {
        Irc16menR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - < IRC16M high speed internal oscillator stabilization flag"]
    #[inline(always)]
    pub fn irc16mstb(&self) -> Irc16mstbR {
        Irc16mstbR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - < differential signal of internal high speed oscillator to RF module enable"]
    #[inline(always)]
    pub fn irc16mrfon(&self) -> Irc16mrfonR {
        Irc16mrfonR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bits 3:7 - < high speed internal oscillator clock trim adjust value"]
    #[inline(always)]
    pub fn irc16madj(&self) -> Irc16madjR {
        Irc16madjR::new(((self.bits >> 3) & 0x1f) as u8)
    }
    #[doc = "Bits 8:15 - < high speed internal oscillator calibration value register"]
    #[inline(always)]
    pub fn irc16mcalib(&self) -> Irc16mcalibR {
        Irc16mcalibR::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bit 16 - < external high speed oscillator enable"]
    #[inline(always)]
    pub fn hxtalen(&self) -> HxtalenR {
        HxtalenR::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - < external crystal oscillator clock stabilization flag"]
    #[inline(always)]
    pub fn hxtalstb(&self) -> HxtalstbR {
        HxtalstbR::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - < external crystal oscillator clock bypass mode enable"]
    #[inline(always)]
    pub fn hxtalbps(&self) -> HxtalbpsR {
        HxtalbpsR::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 20 - < PLLDIG power up"]
    #[inline(always)]
    pub fn plldigpu(&self) -> PlldigpuR {
        PlldigpuR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - < PLLDIG enable"]
    #[inline(always)]
    pub fn plldigen(&self) -> PlldigenR {
        PlldigenR::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - < HXTAL clock monitor enable"]
    #[inline(always)]
    pub fn rfckmen(&self) -> RfckmenR {
        RfckmenR::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - < PLLDIG clock stabilization flag"]
    #[inline(always)]
    pub fn plldigstb(&self) -> PlldigstbR {
        PlldigstbR::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 28 - < high speed crystal oscillator (HXTAL) power up"]
    #[inline(always)]
    pub fn hxtalpu(&self) -> HxtalpuR {
        HxtalpuR::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 31 - < high speed crystal oscillator ready set by software"]
    #[inline(always)]
    pub fn hxtalready(&self) -> HxtalreadyR {
        HxtalreadyR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - < internal high speed oscillator enable"]
    #[inline(always)]
    pub fn irc16men(&mut self) -> Irc16menW<'_, CtlSpec> {
        Irc16menW::new(self, 0)
    }
    #[doc = "Bit 1 - < IRC16M high speed internal oscillator stabilization flag"]
    #[inline(always)]
    pub fn irc16mstb(&mut self) -> Irc16mstbW<'_, CtlSpec> {
        Irc16mstbW::new(self, 1)
    }
    #[doc = "Bit 2 - < differential signal of internal high speed oscillator to RF module enable"]
    #[inline(always)]
    pub fn irc16mrfon(&mut self) -> Irc16mrfonW<'_, CtlSpec> {
        Irc16mrfonW::new(self, 2)
    }
    #[doc = "Bits 3:7 - < high speed internal oscillator clock trim adjust value"]
    #[inline(always)]
    pub fn irc16madj(&mut self) -> Irc16madjW<'_, CtlSpec> {
        Irc16madjW::new(self, 3)
    }
    #[doc = "Bits 8:15 - < high speed internal oscillator calibration value register"]
    #[inline(always)]
    pub fn irc16mcalib(&mut self) -> Irc16mcalibW<'_, CtlSpec> {
        Irc16mcalibW::new(self, 8)
    }
    #[doc = "Bit 16 - < external high speed oscillator enable"]
    #[inline(always)]
    pub fn hxtalen(&mut self) -> HxtalenW<'_, CtlSpec> {
        HxtalenW::new(self, 16)
    }
    #[doc = "Bit 17 - < external crystal oscillator clock stabilization flag"]
    #[inline(always)]
    pub fn hxtalstb(&mut self) -> HxtalstbW<'_, CtlSpec> {
        HxtalstbW::new(self, 17)
    }
    #[doc = "Bit 18 - < external crystal oscillator clock bypass mode enable"]
    #[inline(always)]
    pub fn hxtalbps(&mut self) -> HxtalbpsW<'_, CtlSpec> {
        HxtalbpsW::new(self, 18)
    }
    #[doc = "Bit 20 - < PLLDIG power up"]
    #[inline(always)]
    pub fn plldigpu(&mut self) -> PlldigpuW<'_, CtlSpec> {
        PlldigpuW::new(self, 20)
    }
    #[doc = "Bit 21 - < PLLDIG enable"]
    #[inline(always)]
    pub fn plldigen(&mut self) -> PlldigenW<'_, CtlSpec> {
        PlldigenW::new(self, 21)
    }
    #[doc = "Bit 22 - < HXTAL clock monitor enable"]
    #[inline(always)]
    pub fn rfckmen(&mut self) -> RfckmenW<'_, CtlSpec> {
        RfckmenW::new(self, 22)
    }
    #[doc = "Bit 23 - < PLLDIG clock stabilization flag"]
    #[inline(always)]
    pub fn plldigstb(&mut self) -> PlldigstbW<'_, CtlSpec> {
        PlldigstbW::new(self, 23)
    }
    #[doc = "Bit 28 - < high speed crystal oscillator (HXTAL) power up"]
    #[inline(always)]
    pub fn hxtalpu(&mut self) -> HxtalpuW<'_, CtlSpec> {
        HxtalpuW::new(self, 28)
    }
    #[doc = "Bit 31 - < high speed crystal oscillator ready set by software"]
    #[inline(always)]
    pub fn hxtalready(&mut self) -> HxtalreadyW<'_, CtlSpec> {
        HxtalreadyW::new(self, 31)
    }
}
#[doc = "< control register\n\nYou can [`read`](crate::Reg::read) this register and get [`ctl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CtlSpec;
impl crate::RegisterSpec for CtlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ctl::R`](R) reader structure"]
impl crate::Readable for CtlSpec {}
#[doc = "`write(|w| ..)` method takes [`ctl::W`](W) writer structure"]
impl crate::Writable for CtlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ctl to value 0"]
impl crate::Resettable for CtlSpec {}
