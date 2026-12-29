#[doc = "Register `WR_JTAG` writer"]
pub type W = crate::W<WrJtagSpec>;
#[doc = "Field `WR_JTAG` writer - 32-bit of key to be compared."]
pub type WrJtagW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl W {
    #[doc = "Bits 0:31 - 32-bit of key to be compared."]
    #[inline(always)]
    pub fn wr_jtag(&mut self) -> WrJtagW<'_, WrJtagSpec> {
        WrJtagW::new(self, 0)
    }
}
#[doc = "Jtag register 1.\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wr_jtag::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct WrJtagSpec;
impl crate::RegisterSpec for WrJtagSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`wr_jtag::W`](W) writer structure"]
impl crate::Writable for WrJtagSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets WR_JTAG to value 0"]
impl crate::Resettable for WrJtagSpec {}
