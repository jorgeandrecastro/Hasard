#[doc = "Register `ge1_th` reader"]
pub type R = crate::R<Ge1ThSpec>;
#[doc = "Register `ge1_th` writer"]
pub type W = crate::W<Ge1ThSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "ge1_th register\n\nYou can [`read`](crate::Reg::read) this register and get [`ge1_th::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ge1_th::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ge1ThSpec;
impl crate::RegisterSpec for Ge1ThSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ge1_th::R`](R) reader structure"]
impl crate::Readable for Ge1ThSpec {}
#[doc = "`write(|w| ..)` method takes [`ge1_th::W`](W) writer structure"]
impl crate::Writable for Ge1ThSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ge1_th to value 0"]
impl crate::Resettable for Ge1ThSpec {}
