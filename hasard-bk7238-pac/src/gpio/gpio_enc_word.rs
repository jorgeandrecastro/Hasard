#[doc = "Register `gpio_enc_word` reader"]
pub type R = crate::R<GpioEncWordSpec>;
#[doc = "Register `gpio_enc_word` writer"]
pub type W = crate::W<GpioEncWordSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "gpio_enc_word register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_enc_word::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_enc_word::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpioEncWordSpec;
impl crate::RegisterSpec for GpioEncWordSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpio_enc_word::R`](R) reader structure"]
impl crate::Readable for GpioEncWordSpec {}
#[doc = "`write(|w| ..)` method takes [`gpio_enc_word::W`](W) writer structure"]
impl crate::Writable for GpioEncWordSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpio_enc_word to value 0"]
impl crate::Resettable for GpioEncWordSpec {}
