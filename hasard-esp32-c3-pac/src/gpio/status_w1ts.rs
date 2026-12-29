#[doc = "Register `STATUS_W1TS` writer"]
pub type W = crate::W<StatusW1tsSpec>;
#[doc = "Field `STATUS_W1TS` writer - GPIO interrupt status set register for GPIO0-25"]
pub type StatusW1tsW<'a, REG> = crate::FieldWriter<'a, REG, 26, u32>;
impl W {
    #[doc = "Bits 0:25 - GPIO interrupt status set register for GPIO0-25"]
    #[inline(always)]
    pub fn status_w1ts(&mut self) -> StatusW1tsW<'_, StatusW1tsSpec> {
        StatusW1tsW::new(self, 0)
    }
}
#[doc = "GPIO interrupt status set register\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`status_w1ts::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct StatusW1tsSpec;
impl crate::RegisterSpec for StatusW1tsSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`status_w1ts::W`](W) writer structure"]
impl crate::Writable for StatusW1tsSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets STATUS_W1TS to value 0"]
impl crate::Resettable for StatusW1tsSpec {}
