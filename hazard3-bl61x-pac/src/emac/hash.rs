#[doc = "Register `hash[%s]` reader"]
pub type R = crate::R<HashSpec>;
#[doc = "Register `hash[%s]` writer"]
pub type W = crate::W<HashSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "Hash register\n\nYou can [`read`](crate::Reg::read) this register and get [`hash::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`hash::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct HashSpec;
impl crate::RegisterSpec for HashSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`hash::R`](R) reader structure"]
impl crate::Readable for HashSpec {}
#[doc = "`write(|w| ..)` method takes [`hash::W`](W) writer structure"]
impl crate::Writable for HashSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets hash[%s] to value 0"]
impl crate::Resettable for HashSpec {}
