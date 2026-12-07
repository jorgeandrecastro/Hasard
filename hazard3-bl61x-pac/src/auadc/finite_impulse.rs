#[doc = "Register `finite_impulse` reader"]
pub type R = crate::R<FiniteImpulseSpec>;
#[doc = "Register `finite_impulse` writer"]
pub type W = crate::W<FiniteImpulseSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "Finite Impulse Response control\n\nYou can [`read`](crate::Reg::read) this register and get [`finite_impulse::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`finite_impulse::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct FiniteImpulseSpec;
impl crate::RegisterSpec for FiniteImpulseSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`finite_impulse::R`](R) reader structure"]
impl crate::Readable for FiniteImpulseSpec {}
#[doc = "`write(|w| ..)` method takes [`finite_impulse::W`](W) writer structure"]
impl crate::Writable for FiniteImpulseSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets finite_impulse to value 0"]
impl crate::Resettable for FiniteImpulseSpec {}
