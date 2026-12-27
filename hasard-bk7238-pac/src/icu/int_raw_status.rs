#[doc = "Register `int_raw_status` reader"]
pub type R = crate::R<IntRawStatusSpec>;
#[doc = "Register `int_raw_status` writer"]
pub type W = crate::W<IntRawStatusSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "int_raw_status register\n\nYou can [`read`](crate::Reg::read) this register and get [`int_raw_status::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`int_raw_status::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IntRawStatusSpec;
impl crate::RegisterSpec for IntRawStatusSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`int_raw_status::R`](R) reader structure"]
impl crate::Readable for IntRawStatusSpec {}
#[doc = "`write(|w| ..)` method takes [`int_raw_status::W`](W) writer structure"]
impl crate::Writable for IntRawStatusSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets int_raw_status to value 0"]
impl crate::Resettable for IntRawStatusSpec {}
