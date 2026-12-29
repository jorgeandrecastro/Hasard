#[doc = "Register `WDTFEED` writer"]
pub type W = crate::W<WdtfeedSpec>;
#[doc = "Field `WDT_FEED` writer - wdt_feed"]
pub type WdtFeedW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl W {
    #[doc = "Bits 0:31 - wdt_feed"]
    #[inline(always)]
    pub fn wdt_feed(&mut self) -> WdtFeedW<'_, WdtfeedSpec> {
        WdtFeedW::new(self, 0)
    }
}
#[doc = "TIMG_WDTFEED_REG.\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wdtfeed::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct WdtfeedSpec;
impl crate::RegisterSpec for WdtfeedSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`wdtfeed::W`](W) writer structure"]
impl crate::Writable for WdtfeedSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets WDTFEED to value 0"]
impl crate::Resettable for WdtfeedSpec {}
