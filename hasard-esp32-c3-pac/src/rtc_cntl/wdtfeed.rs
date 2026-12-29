#[doc = "Register `WDTFEED` writer"]
pub type W = crate::W<WdtfeedSpec>;
#[doc = "Field `WDT_FEED` writer - sw feed rtc wdt"]
pub type WdtFeedW<'a, REG> = crate::BitWriter<'a, REG>;
impl W {
    #[doc = "Bit 31 - sw feed rtc wdt"]
    #[inline(always)]
    pub fn wdt_feed(&mut self) -> WdtFeedW<'_, WdtfeedSpec> {
        WdtFeedW::new(self, 31)
    }
}
#[doc = "rtc configure register\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wdtfeed::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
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
