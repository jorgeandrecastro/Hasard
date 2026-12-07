#[doc = "Register `receive_data[%s]` reader"]
pub type R = crate::R<ReceiveDataSpec>;
#[doc = "Register `receive_data[%s]` writer"]
pub type W = crate::W<ReceiveDataSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "??\n\nYou can [`read`](crate::Reg::read) this register and get [`receive_data::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`receive_data::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ReceiveDataSpec;
impl crate::RegisterSpec for ReceiveDataSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`receive_data::R`](R) reader structure"]
impl crate::Readable for ReceiveDataSpec {}
#[doc = "`write(|w| ..)` method takes [`receive_data::W`](W) writer structure"]
impl crate::Writable for ReceiveDataSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets receive_data[%s] to value 0"]
impl crate::Resettable for ReceiveDataSpec {}
