#[doc = "Register `pec` reader"]
pub type R = crate::R<PecSpec>;
#[doc = "Register `pec` writer"]
pub type W = crate::W<PecSpec>;
#[doc = "Field `pecv` reader - < Packet Error Checking Value that calculated by hardware when PEC is enabled"]
pub type PecvR = crate::FieldReader;
#[doc = "Field `pecv` writer - < Packet Error Checking Value that calculated by hardware when PEC is enabled"]
pub type PecvW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
impl R {
    #[doc = "Bits 0:7 - < Packet Error Checking Value that calculated by hardware when PEC is enabled"]
    #[inline(always)]
    pub fn pecv(&self) -> PecvR {
        PecvR::new((self.bits & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7 - < Packet Error Checking Value that calculated by hardware when PEC is enabled"]
    #[inline(always)]
    pub fn pecv(&mut self) -> PecvW<'_, PecSpec> {
        PecvW::new(self, 0)
    }
}
#[doc = "< I2C PEC register\n\nYou can [`read`](crate::Reg::read) this register and get [`pec::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pec::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PecSpec;
impl crate::RegisterSpec for PecSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pec::R`](R) reader structure"]
impl crate::Readable for PecSpec {}
#[doc = "`write(|w| ..)` method takes [`pec::W`](W) writer structure"]
impl crate::Writable for PecSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets pec to value 0"]
impl crate::Resettable for PecSpec {}
