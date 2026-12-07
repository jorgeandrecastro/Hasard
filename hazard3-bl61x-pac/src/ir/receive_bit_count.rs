#[doc = "Register `receive_bit_count` reader"]
pub type R = crate::R<ReceiveBitCountSpec>;
#[doc = "Register `receive_bit_count` writer"]
pub type W = crate::W<ReceiveBitCountSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "??\n\nYou can [`read`](crate::Reg::read) this register and get [`receive_bit_count::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`receive_bit_count::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ReceiveBitCountSpec;
impl crate::RegisterSpec for ReceiveBitCountSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`receive_bit_count::R`](R) reader structure"]
impl crate::Readable for ReceiveBitCountSpec {}
#[doc = "`write(|w| ..)` method takes [`receive_bit_count::W`](W) writer structure"]
impl crate::Writable for ReceiveBitCountSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets receive_bit_count to value 0"]
impl crate::Resettable for ReceiveBitCountSpec {}
