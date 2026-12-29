#[doc = "Register `SET_MESSAGE_END` writer"]
pub type W = crate::W<SetMessageEndSpec>;
#[doc = "Field `SET_TEXT_END` writer - Start hardware padding."]
pub type SetTextEndW<'a, REG> = crate::BitWriter<'a, REG>;
impl W {
    #[doc = "Bit 0 - Start hardware padding."]
    #[inline(always)]
    pub fn set_text_end(&mut self) -> SetTextEndW<'_, SetMessageEndSpec> {
        SetTextEndW::new(self, 0)
    }
}
#[doc = "Process control register 3.\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`set_message_end::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SetMessageEndSpec;
impl crate::RegisterSpec for SetMessageEndSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`set_message_end::W`](W) writer structure"]
impl crate::Writable for SetMessageEndSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets SET_MESSAGE_END to value 0"]
impl crate::Resettable for SetMessageEndSpec {}
