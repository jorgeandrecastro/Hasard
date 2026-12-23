#[doc = "Register `stat` reader"]
pub type R = crate::R<StatSpec>;
#[doc = "Register `stat` writer"]
pub type W = crate::W<StatSpec>;
#[doc = "Field `wde` reader - < analog watchdog event flag"]
pub type WdeR = crate::BitReader;
#[doc = "Field `wde` writer - < analog watchdog event flag"]
pub type WdeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `eoc` reader - < end of conversion"]
pub type EocR = crate::BitReader;
#[doc = "Field `eoc` writer - < end of conversion"]
pub type EocW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `eoic` reader - < inserted channel end of conversion"]
pub type EoicR = crate::BitReader;
#[doc = "Field `eoic` writer - < inserted channel end of conversion"]
pub type EoicW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `stic` reader - < inserted channel start flag"]
pub type SticR = crate::BitReader;
#[doc = "Field `stic` writer - < inserted channel start flag"]
pub type SticW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `strc` reader - < routine channel start flag"]
pub type StrcR = crate::BitReader;
#[doc = "Field `strc` writer - < routine channel start flag"]
pub type StrcW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `rovf` reader - < routine data register overflow"]
pub type RovfR = crate::BitReader;
#[doc = "Field `rovf` writer - < routine data register overflow"]
pub type RovfW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - < analog watchdog event flag"]
    #[inline(always)]
    pub fn wde(&self) -> WdeR {
        WdeR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - < end of conversion"]
    #[inline(always)]
    pub fn eoc(&self) -> EocR {
        EocR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - < inserted channel end of conversion"]
    #[inline(always)]
    pub fn eoic(&self) -> EoicR {
        EoicR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - < inserted channel start flag"]
    #[inline(always)]
    pub fn stic(&self) -> SticR {
        SticR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - < routine channel start flag"]
    #[inline(always)]
    pub fn strc(&self) -> StrcR {
        StrcR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - < routine data register overflow"]
    #[inline(always)]
    pub fn rovf(&self) -> RovfR {
        RovfR::new(((self.bits >> 5) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - < analog watchdog event flag"]
    #[inline(always)]
    pub fn wde(&mut self) -> WdeW<'_, StatSpec> {
        WdeW::new(self, 0)
    }
    #[doc = "Bit 1 - < end of conversion"]
    #[inline(always)]
    pub fn eoc(&mut self) -> EocW<'_, StatSpec> {
        EocW::new(self, 1)
    }
    #[doc = "Bit 2 - < inserted channel end of conversion"]
    #[inline(always)]
    pub fn eoic(&mut self) -> EoicW<'_, StatSpec> {
        EoicW::new(self, 2)
    }
    #[doc = "Bit 3 - < inserted channel start flag"]
    #[inline(always)]
    pub fn stic(&mut self) -> SticW<'_, StatSpec> {
        SticW::new(self, 3)
    }
    #[doc = "Bit 4 - < routine channel start flag"]
    #[inline(always)]
    pub fn strc(&mut self) -> StrcW<'_, StatSpec> {
        StrcW::new(self, 4)
    }
    #[doc = "Bit 5 - < routine data register overflow"]
    #[inline(always)]
    pub fn rovf(&mut self) -> RovfW<'_, StatSpec> {
        RovfW::new(self, 5)
    }
}
#[doc = "< ADC status register\n\nYou can [`read`](crate::Reg::read) this register and get [`stat::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`stat::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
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
