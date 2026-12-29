#[doc = "Register `SIGMADELTA%s` reader"]
pub type R = crate::R<SigmadeltaSpec>;
#[doc = "Register `SIGMADELTA%s` writer"]
pub type W = crate::W<SigmadeltaSpec>;
#[doc = "Field `SD0_IN` reader - This field is used to configure the duty cycle of sigma delta modulation output."]
pub type Sd0InR = crate::FieldReader;
#[doc = "Field `SD0_IN` writer - This field is used to configure the duty cycle of sigma delta modulation output."]
pub type Sd0InW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `SD0_PRESCALE` reader - This field is used to set a divider value to divide APB clock."]
pub type Sd0PrescaleR = crate::FieldReader;
#[doc = "Field `SD0_PRESCALE` writer - This field is used to set a divider value to divide APB clock."]
pub type Sd0PrescaleW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
impl R {
    #[doc = "Bits 0:7 - This field is used to configure the duty cycle of sigma delta modulation output."]
    #[inline(always)]
    pub fn sd0_in(&self) -> Sd0InR {
        Sd0InR::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - This field is used to set a divider value to divide APB clock."]
    #[inline(always)]
    pub fn sd0_prescale(&self) -> Sd0PrescaleR {
        Sd0PrescaleR::new(((self.bits >> 8) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7 - This field is used to configure the duty cycle of sigma delta modulation output."]
    #[inline(always)]
    pub fn sd0_in(&mut self) -> Sd0InW<'_, SigmadeltaSpec> {
        Sd0InW::new(self, 0)
    }
    #[doc = "Bits 8:15 - This field is used to set a divider value to divide APB clock."]
    #[inline(always)]
    pub fn sd0_prescale(&mut self) -> Sd0PrescaleW<'_, SigmadeltaSpec> {
        Sd0PrescaleW::new(self, 8)
    }
}
#[doc = "Duty Cycle Configure Register of SDM%s\n\nYou can [`read`](crate::Reg::read) this register and get [`sigmadelta::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`sigmadelta::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SigmadeltaSpec;
impl crate::RegisterSpec for SigmadeltaSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`sigmadelta::R`](R) reader structure"]
impl crate::Readable for SigmadeltaSpec {}
#[doc = "`write(|w| ..)` method takes [`sigmadelta::W`](W) writer structure"]
impl crate::Writable for SigmadeltaSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets SIGMADELTA%s to value 0xff00"]
impl crate::Resettable for SigmadeltaSpec {
    const RESET_VALUE: u32 = 0xff00;
}
