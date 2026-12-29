#[doc = "Register `FIB_SEL` reader"]
pub type R = crate::R<FibSelSpec>;
#[doc = "Register `FIB_SEL` writer"]
pub type W = crate::W<FibSelSpec>;
#[doc = "Field `FIB_SEL` reader - select use analog fib signal"]
pub type FibSelR = crate::FieldReader;
#[doc = "Field `FIB_SEL` writer - select use analog fib signal"]
pub type FibSelW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
impl R {
    #[doc = "Bits 0:2 - select use analog fib signal"]
    #[inline(always)]
    pub fn fib_sel(&self) -> FibSelR {
        FibSelR::new((self.bits & 7) as u8)
    }
}
impl W {
    #[doc = "Bits 0:2 - select use analog fib signal"]
    #[inline(always)]
    pub fn fib_sel(&mut self) -> FibSelW<'_, FibSelSpec> {
        FibSelW::new(self, 0)
    }
}
#[doc = "rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`fib_sel::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`fib_sel::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct FibSelSpec;
impl crate::RegisterSpec for FibSelSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`fib_sel::R`](R) reader structure"]
impl crate::Readable for FibSelSpec {}
#[doc = "`write(|w| ..)` method takes [`fib_sel::W`](W) writer structure"]
impl crate::Writable for FibSelSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets FIB_SEL to value 0x07"]
impl crate::Resettable for FibSelSpec {
    const RESET_VALUE: u32 = 0x07;
}
