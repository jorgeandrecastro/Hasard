#[doc = "Register `input` writer"]
pub type W = crate::W<InputSpec>;
#[doc = "Field `data` writer - Write data value into checksum calculator"]
pub type DataW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl W {
    #[doc = "Bits 0:31 - Write data value into checksum calculator"]
    #[inline(always)]
    pub fn data(&mut self) -> DataW<'_, InputSpec> {
        DataW::new(self, 0)
    }
}
#[doc = "Data input register\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`input::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct InputSpec;
impl crate::RegisterSpec for InputSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`input::W`](W) writer structure"]
impl crate::Writable for InputSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets input to value 0"]
impl crate::Resettable for InputSpec {}
