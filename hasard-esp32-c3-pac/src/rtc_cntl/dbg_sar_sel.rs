#[doc = "Register `DBG_SAR_SEL` reader"]
pub type R = crate::R<DbgSarSelSpec>;
#[doc = "Register `DBG_SAR_SEL` writer"]
pub type W = crate::W<DbgSarSelSpec>;
#[doc = "Field `SAR_DEBUG_SEL` reader - use for debug"]
pub type SarDebugSelR = crate::FieldReader;
#[doc = "Field `SAR_DEBUG_SEL` writer - use for debug"]
pub type SarDebugSelW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
impl R {
    #[doc = "Bits 27:31 - use for debug"]
    #[inline(always)]
    pub fn sar_debug_sel(&self) -> SarDebugSelR {
        SarDebugSelR::new(((self.bits >> 27) & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Bits 27:31 - use for debug"]
    #[inline(always)]
    pub fn sar_debug_sel(&mut self) -> SarDebugSelW<'_, DbgSarSelSpec> {
        SarDebugSelW::new(self, 27)
    }
}
#[doc = "rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`dbg_sar_sel::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dbg_sar_sel::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DbgSarSelSpec;
impl crate::RegisterSpec for DbgSarSelSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dbg_sar_sel::R`](R) reader structure"]
impl crate::Readable for DbgSarSelSpec {}
#[doc = "`write(|w| ..)` method takes [`dbg_sar_sel::W`](W) writer structure"]
impl crate::Writable for DbgSarSelSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DBG_SAR_SEL to value 0"]
impl crate::Resettable for DbgSarSelSpec {}
