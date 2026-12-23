#[doc = "Register `ctl` reader"]
pub type R = crate::R<CtlSpec>;
#[doc = "Register `ctl` writer"]
pub type W = crate::W<CtlSpec>;
#[doc = "Field `cnt` reader - < WWDGT counter value"]
pub type CntR = crate::FieldReader;
#[doc = "Field `cnt` writer - < WWDGT counter value"]
pub type CntW<'a, REG> = crate::FieldWriter<'a, REG, 7>;
#[doc = "Field `wdgten` reader - < WWDGT counter enable"]
pub type WdgtenR = crate::BitReader;
#[doc = "Field `wdgten` writer - < WWDGT counter enable"]
pub type WdgtenW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:6 - < WWDGT counter value"]
    #[inline(always)]
    pub fn cnt(&self) -> CntR {
        CntR::new((self.bits & 0x7f) as u8)
    }
    #[doc = "Bit 7 - < WWDGT counter enable"]
    #[inline(always)]
    pub fn wdgten(&self) -> WdgtenR {
        WdgtenR::new(((self.bits >> 7) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:6 - < WWDGT counter value"]
    #[inline(always)]
    pub fn cnt(&mut self) -> CntW<'_, CtlSpec> {
        CntW::new(self, 0)
    }
    #[doc = "Bit 7 - < WWDGT counter enable"]
    #[inline(always)]
    pub fn wdgten(&mut self) -> WdgtenW<'_, CtlSpec> {
        WdgtenW::new(self, 7)
    }
}
#[doc = "< WWDGT control register\n\nYou can [`read`](crate::Reg::read) this register and get [`ctl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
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
