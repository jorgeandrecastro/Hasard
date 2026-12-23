#[doc = "Register `cfg` reader"]
pub type R = crate::R<CfgSpec>;
#[doc = "Register `cfg` writer"]
pub type W = crate::W<CfgSpec>;
#[doc = "Field `win` reader - < WWDGT counter window value"]
pub type WinR = crate::FieldReader;
#[doc = "Field `win` writer - < WWDGT counter window value"]
pub type WinW<'a, REG> = crate::FieldWriter<'a, REG, 7>;
#[doc = "Field `psc` reader - < WWDGT prescaler divider value"]
pub type PscR = crate::FieldReader;
#[doc = "Field `psc` writer - < WWDGT prescaler divider value"]
pub type PscW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `ewie` reader - < WWDGT early wakeup interrupt enable"]
pub type EwieR = crate::BitReader;
#[doc = "Field `ewie` writer - < WWDGT early wakeup interrupt enable"]
pub type EwieW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:6 - < WWDGT counter window value"]
    #[inline(always)]
    pub fn win(&self) -> WinR {
        WinR::new((self.bits & 0x7f) as u8)
    }
    #[doc = "Bits 7:8 - < WWDGT prescaler divider value"]
    #[inline(always)]
    pub fn psc(&self) -> PscR {
        PscR::new(((self.bits >> 7) & 3) as u8)
    }
    #[doc = "Bit 9 - < WWDGT early wakeup interrupt enable"]
    #[inline(always)]
    pub fn ewie(&self) -> EwieR {
        EwieR::new(((self.bits >> 9) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:6 - < WWDGT counter window value"]
    #[inline(always)]
    pub fn win(&mut self) -> WinW<'_, CfgSpec> {
        WinW::new(self, 0)
    }
    #[doc = "Bits 7:8 - < WWDGT prescaler divider value"]
    #[inline(always)]
    pub fn psc(&mut self) -> PscW<'_, CfgSpec> {
        PscW::new(self, 7)
    }
    #[doc = "Bit 9 - < WWDGT early wakeup interrupt enable"]
    #[inline(always)]
    pub fn ewie(&mut self) -> EwieW<'_, CfgSpec> {
        EwieW::new(self, 9)
    }
}
#[doc = "< WWDGT configuration register\n\nYou can [`read`](crate::Reg::read) this register and get [`cfg::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cfg::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CfgSpec;
impl crate::RegisterSpec for CfgSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cfg::R`](R) reader structure"]
impl crate::Readable for CfgSpec {}
#[doc = "`write(|w| ..)` method takes [`cfg::W`](W) writer structure"]
impl crate::Writable for CfgSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets cfg to value 0"]
impl crate::Resettable for CfgSpec {}
