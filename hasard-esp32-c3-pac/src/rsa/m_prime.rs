#[doc = "Register `M_PRIME` reader"]
pub type R = crate::R<MPrimeSpec>;
#[doc = "Register `M_PRIME` writer"]
pub type W = crate::W<MPrimeSpec>;
#[doc = "Field `M_PRIME` reader - Those bits stores m'"]
pub type MPrimeR = crate::FieldReader<u32>;
#[doc = "Field `M_PRIME` writer - Those bits stores m'"]
pub type MPrimeW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - Those bits stores m'"]
    #[inline(always)]
    pub fn m_prime(&self) -> MPrimeR {
        MPrimeR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - Those bits stores m'"]
    #[inline(always)]
    pub fn m_prime(&mut self) -> MPrimeW<'_, MPrimeSpec> {
        MPrimeW::new(self, 0)
    }
}
#[doc = "RSA M_prime register\n\nYou can [`read`](crate::Reg::read) this register and get [`m_prime::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`m_prime::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct MPrimeSpec;
impl crate::RegisterSpec for MPrimeSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`m_prime::R`](R) reader structure"]
impl crate::Readable for MPrimeSpec {}
#[doc = "`write(|w| ..)` method takes [`m_prime::W`](W) writer structure"]
impl crate::Writable for MPrimeSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets M_PRIME to value 0"]
impl crate::Resettable for MPrimeSpec {}
