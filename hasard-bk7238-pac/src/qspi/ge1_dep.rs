#[doc = "Register `ge1_dep` reader"]
pub type R = crate::R<Ge1DepSpec>;
#[doc = "Register `ge1_dep` writer"]
pub type W = crate::W<Ge1DepSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "ge1_dep register\n\nYou can [`read`](crate::Reg::read) this register and get [`ge1_dep::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ge1_dep::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ge1DepSpec;
impl crate::RegisterSpec for Ge1DepSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ge1_dep::R`](R) reader structure"]
impl crate::Readable for Ge1DepSpec {}
#[doc = "`write(|w| ..)` method takes [`ge1_dep::W`](W) writer structure"]
impl crate::Writable for Ge1DepSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ge1_dep to value 0"]
impl crate::Resettable for Ge1DepSpec {}
