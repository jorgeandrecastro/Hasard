#[doc = "Register `PG_CTRL` reader"]
pub type R = crate::R<PgCtrlSpec>;
#[doc = "Register `PG_CTRL` writer"]
pub type W = crate::W<PgCtrlSpec>;
#[doc = "Field `POWER_GLITCH_DSENSE` reader - power glitch desense"]
pub type PowerGlitchDsenseR = crate::FieldReader;
#[doc = "Field `POWER_GLITCH_DSENSE` writer - power glitch desense"]
pub type PowerGlitchDsenseW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `POWER_GLITCH_FORCE_PD` reader - force disable power glitch"]
pub type PowerGlitchForcePdR = crate::BitReader;
#[doc = "Field `POWER_GLITCH_FORCE_PD` writer - force disable power glitch"]
pub type PowerGlitchForcePdW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `POWER_GLITCH_FORCE_PU` reader - force enable power glitch"]
pub type PowerGlitchForcePuR = crate::BitReader;
#[doc = "Field `POWER_GLITCH_FORCE_PU` writer - force enable power glitch"]
pub type PowerGlitchForcePuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `POWER_GLITCH_EFUSE_SEL` reader - use efuse value control power glitch enable"]
pub type PowerGlitchEfuseSelR = crate::BitReader;
#[doc = "Field `POWER_GLITCH_EFUSE_SEL` writer - use efuse value control power glitch enable"]
pub type PowerGlitchEfuseSelW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `POWER_GLITCH_EN` reader - enable power glitch"]
pub type PowerGlitchEnR = crate::BitReader;
#[doc = "Field `POWER_GLITCH_EN` writer - enable power glitch"]
pub type PowerGlitchEnW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 26:27 - power glitch desense"]
    #[inline(always)]
    pub fn power_glitch_dsense(&self) -> PowerGlitchDsenseR {
        PowerGlitchDsenseR::new(((self.bits >> 26) & 3) as u8)
    }
    #[doc = "Bit 28 - force disable power glitch"]
    #[inline(always)]
    pub fn power_glitch_force_pd(&self) -> PowerGlitchForcePdR {
        PowerGlitchForcePdR::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - force enable power glitch"]
    #[inline(always)]
    pub fn power_glitch_force_pu(&self) -> PowerGlitchForcePuR {
        PowerGlitchForcePuR::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - use efuse value control power glitch enable"]
    #[inline(always)]
    pub fn power_glitch_efuse_sel(&self) -> PowerGlitchEfuseSelR {
        PowerGlitchEfuseSelR::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - enable power glitch"]
    #[inline(always)]
    pub fn power_glitch_en(&self) -> PowerGlitchEnR {
        PowerGlitchEnR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 26:27 - power glitch desense"]
    #[inline(always)]
    pub fn power_glitch_dsense(&mut self) -> PowerGlitchDsenseW<'_, PgCtrlSpec> {
        PowerGlitchDsenseW::new(self, 26)
    }
    #[doc = "Bit 28 - force disable power glitch"]
    #[inline(always)]
    pub fn power_glitch_force_pd(&mut self) -> PowerGlitchForcePdW<'_, PgCtrlSpec> {
        PowerGlitchForcePdW::new(self, 28)
    }
    #[doc = "Bit 29 - force enable power glitch"]
    #[inline(always)]
    pub fn power_glitch_force_pu(&mut self) -> PowerGlitchForcePuW<'_, PgCtrlSpec> {
        PowerGlitchForcePuW::new(self, 29)
    }
    #[doc = "Bit 30 - use efuse value control power glitch enable"]
    #[inline(always)]
    pub fn power_glitch_efuse_sel(&mut self) -> PowerGlitchEfuseSelW<'_, PgCtrlSpec> {
        PowerGlitchEfuseSelW::new(self, 30)
    }
    #[doc = "Bit 31 - enable power glitch"]
    #[inline(always)]
    pub fn power_glitch_en(&mut self) -> PowerGlitchEnW<'_, PgCtrlSpec> {
        PowerGlitchEnW::new(self, 31)
    }
}
#[doc = "rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`pg_ctrl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pg_ctrl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PgCtrlSpec;
impl crate::RegisterSpec for PgCtrlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pg_ctrl::R`](R) reader structure"]
impl crate::Readable for PgCtrlSpec {}
#[doc = "`write(|w| ..)` method takes [`pg_ctrl::W`](W) writer structure"]
impl crate::Writable for PgCtrlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets PG_CTRL to value 0"]
impl crate::Resettable for PgCtrlSpec {}
