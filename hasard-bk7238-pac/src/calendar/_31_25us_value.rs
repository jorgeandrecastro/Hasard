#[doc = "Register `31_25us_value` reader"]
pub type R = crate::R<_31_25usValueSpec>;
#[doc = "Register `31_25us_value` writer"]
pub type W = crate::W<_31_25usValueSpec>;
#[doc = "Field `cal_31_25us` reader - "]
pub type Cal31_25usR = crate::FieldReader<u16>;
#[doc = "Field `cal_31_25us` writer - "]
pub type Cal31_25usW<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
impl R {
    #[doc = "Bits 0:15"]
    #[inline(always)]
    pub fn cal_31_25us(&self) -> Cal31_25usR {
        Cal31_25usR::new((self.bits & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15"]
    #[inline(always)]
    pub fn cal_31_25us(&mut self) -> Cal31_25usW<'_, _31_25usValueSpec> {
        Cal31_25usW::new(self, 0)
    }
}
#[doc = "31_25us_value register\n\nYou can [`read`](crate::Reg::read) this register and get [`_31_25us_value::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`_31_25us_value::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct _31_25usValueSpec;
impl crate::RegisterSpec for _31_25usValueSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`_31_25us_value::R`](R) reader structure"]
impl crate::Readable for _31_25usValueSpec {}
#[doc = "`write(|w| ..)` method takes [`_31_25us_value::W`](W) writer structure"]
impl crate::Writable for _31_25usValueSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets 31_25us_value to value 0"]
impl crate::Resettable for _31_25usValueSpec {}
