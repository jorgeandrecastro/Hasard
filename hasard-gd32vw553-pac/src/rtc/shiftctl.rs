#[doc = "Register `shiftctl` reader"]
pub type R = crate::R<ShiftctlSpec>;
#[doc = "Register `shiftctl` writer"]
pub type W = crate::W<ShiftctlSpec>;
#[doc = "Field `sfs` reader - < subtract a fraction of a second"]
pub type SfsR = crate::FieldReader<u16>;
#[doc = "Field `sfs` writer - < subtract a fraction of a second"]
pub type SfsW<'a, REG> = crate::FieldWriter<'a, REG, 15, u16>;
#[doc = "Field `a1s` reader - < one second add"]
pub type A1sR = crate::BitReader;
#[doc = "Field `a1s` writer - < one second add"]
pub type A1sW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:14 - < subtract a fraction of a second"]
    #[inline(always)]
    pub fn sfs(&self) -> SfsR {
        SfsR::new((self.bits & 0x7fff) as u16)
    }
    #[doc = "Bit 31 - < one second add"]
    #[inline(always)]
    pub fn a1s(&self) -> A1sR {
        A1sR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:14 - < subtract a fraction of a second"]
    #[inline(always)]
    pub fn sfs(&mut self) -> SfsW<'_, ShiftctlSpec> {
        SfsW::new(self, 0)
    }
    #[doc = "Bit 31 - < one second add"]
    #[inline(always)]
    pub fn a1s(&mut self) -> A1sW<'_, ShiftctlSpec> {
        A1sW::new(self, 31)
    }
}
#[doc = "< RTC shift function control register\n\nYou can [`read`](crate::Reg::read) this register and get [`shiftctl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`shiftctl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ShiftctlSpec;
impl crate::RegisterSpec for ShiftctlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`shiftctl::R`](R) reader structure"]
impl crate::Readable for ShiftctlSpec {}
#[doc = "`write(|w| ..)` method takes [`shiftctl::W`](W) writer structure"]
impl crate::Writable for ShiftctlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets shiftctl to value 0"]
impl crate::Resettable for ShiftctlSpec {}
