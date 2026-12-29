#[doc = "Register `SET_MESSAGE_ONE` writer"]
pub type W = crate::W<SetMessageOneSpec>;
#[doc = "Field `SET_TEXT_ONE` writer - Call SHA to calculate one message block."]
pub type SetTextOneW<'a, REG> = crate::BitWriter<'a, REG>;
impl W {
    #[doc = "Bit 0 - Call SHA to calculate one message block."]
    #[inline(always)]
    pub fn set_text_one(&mut self) -> SetTextOneW<'_, SetMessageOneSpec> {
        SetTextOneW::new(self, 0)
    }
}
#[doc = "Process control register 1.\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`set_message_one::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SetMessageOneSpec;
impl crate::RegisterSpec for SetMessageOneSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`set_message_one::W`](W) writer structure"]
impl crate::Writable for SetMessageOneSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets SET_MESSAGE_ONE to value 0"]
impl crate::Resettable for SetMessageOneSpec {}
