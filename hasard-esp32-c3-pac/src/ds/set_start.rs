#[doc = "Register `SET_START` writer"]
pub type W = crate::W<SetStartSpec>;
#[doc = "Field `SET_START` writer - set this bit to start DS operation."]
pub type SetStartW<'a, REG> = crate::BitWriter<'a, REG>;
impl W {
    #[doc = "Bit 0 - set this bit to start DS operation."]
    #[inline(always)]
    pub fn set_start(&mut self) -> SetStartW<'_, SetStartSpec> {
        SetStartW::new(self, 0)
    }
}
#[doc = "DS start control register\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`set_start::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SetStartSpec;
impl crate::RegisterSpec for SetStartSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`set_start::W`](W) writer structure"]
impl crate::Writable for SetStartSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets SET_START to value 0"]
impl crate::Resettable for SetStartSpec {}
