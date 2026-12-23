#[doc = "Register `rstsck` reader"]
pub type R = crate::R<RstsckSpec>;
#[doc = "Register `rstsck` writer"]
pub type W = crate::W<RstsckSpec>;
#[doc = "Field `irc32ken` reader - < IRC32K enable"]
pub type Irc32kenR = crate::BitReader;
#[doc = "Field `irc32ken` writer - < IRC32K enable"]
pub type Irc32kenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `irc32kstb` reader - < IRC32K stabilization flag"]
pub type Irc32kstbR = crate::BitReader;
#[doc = "Field `irc32kstb` writer - < IRC32K stabilization flag"]
pub type Irc32kstbW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `rstfc` reader - < reset flag clear"]
pub type RstfcR = crate::BitReader;
#[doc = "Field `rstfc` writer - < reset flag clear"]
pub type RstfcW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `eprstf` reader - < external pin reset flag"]
pub type EprstfR = crate::BitReader;
#[doc = "Field `eprstf` writer - < external pin reset flag"]
pub type EprstfW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `porrstf` reader - < power reset flag"]
pub type PorrstfR = crate::BitReader;
#[doc = "Field `porrstf` writer - < power reset flag"]
pub type PorrstfW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `swrstf` reader - < software reset flag"]
pub type SwrstfR = crate::BitReader;
#[doc = "Field `swrstf` writer - < software reset flag"]
pub type SwrstfW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `fwdgtrstf` reader - < free watch dog timer reset flag"]
pub type FwdgtrstfR = crate::BitReader;
#[doc = "Field `fwdgtrstf` writer - < free watch dog timer reset flag"]
pub type FwdgtrstfW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `wwdgtrstf` reader - < window watch dog timer reset flag"]
pub type WwdgtrstfR = crate::BitReader;
#[doc = "Field `wwdgtrstf` writer - < window watch dog timer reset flag"]
pub type WwdgtrstfW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `lprstf` reader - < low-power reset flag"]
pub type LprstfR = crate::BitReader;
#[doc = "Field `lprstf` writer - < low-power reset flag"]
pub type LprstfW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - < IRC32K enable"]
    #[inline(always)]
    pub fn irc32ken(&self) -> Irc32kenR {
        Irc32kenR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - < IRC32K stabilization flag"]
    #[inline(always)]
    pub fn irc32kstb(&self) -> Irc32kstbR {
        Irc32kstbR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 24 - < reset flag clear"]
    #[inline(always)]
    pub fn rstfc(&self) -> RstfcR {
        RstfcR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 26 - < external pin reset flag"]
    #[inline(always)]
    pub fn eprstf(&self) -> EprstfR {
        EprstfR::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - < power reset flag"]
    #[inline(always)]
    pub fn porrstf(&self) -> PorrstfR {
        PorrstfR::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - < software reset flag"]
    #[inline(always)]
    pub fn swrstf(&self) -> SwrstfR {
        SwrstfR::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - < free watch dog timer reset flag"]
    #[inline(always)]
    pub fn fwdgtrstf(&self) -> FwdgtrstfR {
        FwdgtrstfR::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - < window watch dog timer reset flag"]
    #[inline(always)]
    pub fn wwdgtrstf(&self) -> WwdgtrstfR {
        WwdgtrstfR::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - < low-power reset flag"]
    #[inline(always)]
    pub fn lprstf(&self) -> LprstfR {
        LprstfR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - < IRC32K enable"]
    #[inline(always)]
    pub fn irc32ken(&mut self) -> Irc32kenW<'_, RstsckSpec> {
        Irc32kenW::new(self, 0)
    }
    #[doc = "Bit 1 - < IRC32K stabilization flag"]
    #[inline(always)]
    pub fn irc32kstb(&mut self) -> Irc32kstbW<'_, RstsckSpec> {
        Irc32kstbW::new(self, 1)
    }
    #[doc = "Bit 24 - < reset flag clear"]
    #[inline(always)]
    pub fn rstfc(&mut self) -> RstfcW<'_, RstsckSpec> {
        RstfcW::new(self, 24)
    }
    #[doc = "Bit 26 - < external pin reset flag"]
    #[inline(always)]
    pub fn eprstf(&mut self) -> EprstfW<'_, RstsckSpec> {
        EprstfW::new(self, 26)
    }
    #[doc = "Bit 27 - < power reset flag"]
    #[inline(always)]
    pub fn porrstf(&mut self) -> PorrstfW<'_, RstsckSpec> {
        PorrstfW::new(self, 27)
    }
    #[doc = "Bit 28 - < software reset flag"]
    #[inline(always)]
    pub fn swrstf(&mut self) -> SwrstfW<'_, RstsckSpec> {
        SwrstfW::new(self, 28)
    }
    #[doc = "Bit 29 - < free watch dog timer reset flag"]
    #[inline(always)]
    pub fn fwdgtrstf(&mut self) -> FwdgtrstfW<'_, RstsckSpec> {
        FwdgtrstfW::new(self, 29)
    }
    #[doc = "Bit 30 - < window watch dog timer reset flag"]
    #[inline(always)]
    pub fn wwdgtrstf(&mut self) -> WwdgtrstfW<'_, RstsckSpec> {
        WwdgtrstfW::new(self, 30)
    }
    #[doc = "Bit 31 - < low-power reset flag"]
    #[inline(always)]
    pub fn lprstf(&mut self) -> LprstfW<'_, RstsckSpec> {
        LprstfW::new(self, 31)
    }
}
#[doc = "< reset source / clock register\n\nYou can [`read`](crate::Reg::read) this register and get [`rstsck::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rstsck::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RstsckSpec;
impl crate::RegisterSpec for RstsckSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rstsck::R`](R) reader structure"]
impl crate::Readable for RstsckSpec {}
#[doc = "`write(|w| ..)` method takes [`rstsck::W`](W) writer structure"]
impl crate::Writable for RstsckSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets rstsck to value 0"]
impl crate::Resettable for RstsckSpec {}
