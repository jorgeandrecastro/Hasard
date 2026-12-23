#[doc = "Register `addctl` reader"]
pub type R = crate::R<AddctlSpec>;
#[doc = "Register `addctl` writer"]
pub type W = crate::W<AddctlSpec>;
#[doc = "Field `trngckdiv` reader - < PLLDIG clock divider factor for TRNG clock"]
pub type TrngckdivR = crate::FieldReader;
#[doc = "Field `trngckdiv` writer - < PLLDIG clock divider factor for TRNG clock"]
pub type TrngckdivW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
impl R {
    #[doc = "Bits 1:5 - < PLLDIG clock divider factor for TRNG clock"]
    #[inline(always)]
    pub fn trngckdiv(&self) -> TrngckdivR {
        TrngckdivR::new(((self.bits >> 1) & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Bits 1:5 - < PLLDIG clock divider factor for TRNG clock"]
    #[inline(always)]
    pub fn trngckdiv(&mut self) -> TrngckdivW<'_, AddctlSpec> {
        TrngckdivW::new(self, 1)
    }
}
#[doc = "< additional clock control register\n\nYou can [`read`](crate::Reg::read) this register and get [`addctl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`addctl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct AddctlSpec;
impl crate::RegisterSpec for AddctlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`addctl::R`](R) reader structure"]
impl crate::Readable for AddctlSpec {}
#[doc = "`write(|w| ..)` method takes [`addctl::W`](W) writer structure"]
impl crate::Writable for AddctlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets addctl to value 0"]
impl crate::Resettable for AddctlSpec {}
