#[doc = "Register `second_value` reader"]
pub type R = crate::R<SecondValueSpec>;
#[doc = "Register `second_value` writer"]
pub type W = crate::W<SecondValueSpec>;
#[doc = "Field `cal_sec_val` reader - "]
pub type CalSecValR = crate::FieldReader<u32>;
#[doc = "Field `cal_sec_val` writer - "]
pub type CalSecValW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31"]
    #[inline(always)]
    pub fn cal_sec_val(&self) -> CalSecValR {
        CalSecValR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31"]
    #[inline(always)]
    pub fn cal_sec_val(&mut self) -> CalSecValW<'_, SecondValueSpec> {
        CalSecValW::new(self, 0)
    }
}
#[doc = "second_value register\n\nYou can [`read`](crate::Reg::read) this register and get [`second_value::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`second_value::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SecondValueSpec;
impl crate::RegisterSpec for SecondValueSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`second_value::R`](R) reader structure"]
impl crate::Readable for SecondValueSpec {}
#[doc = "`write(|w| ..)` method takes [`second_value::W`](W) writer structure"]
impl crate::Writable for SecondValueSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets second_value to value 0"]
impl crate::Resettable for SecondValueSpec {}
