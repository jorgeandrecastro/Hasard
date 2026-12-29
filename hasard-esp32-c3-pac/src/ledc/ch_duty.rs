#[doc = "Register `CH%s_DUTY` reader"]
pub type R = crate::R<ChDutySpec>;
#[doc = "Register `CH%s_DUTY` writer"]
pub type W = crate::W<ChDutySpec>;
#[doc = "Field `DUTY` reader - reg_duty_lsch0."]
pub type DutyR = crate::FieldReader<u32>;
#[doc = "Field `DUTY` writer - reg_duty_lsch0."]
pub type DutyW<'a, REG> = crate::FieldWriter<'a, REG, 19, u32>;
impl R {
    #[doc = "Bits 0:18 - reg_duty_lsch0."]
    #[inline(always)]
    pub fn duty(&self) -> DutyR {
        DutyR::new(self.bits & 0x0007_ffff)
    }
}
impl W {
    #[doc = "Bits 0:18 - reg_duty_lsch0."]
    #[inline(always)]
    pub fn duty(&mut self) -> DutyW<'_, ChDutySpec> {
        DutyW::new(self, 0)
    }
}
#[doc = "LEDC_LSCH%s_DUTY.\n\nYou can [`read`](crate::Reg::read) this register and get [`ch_duty::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ch_duty::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ChDutySpec;
impl crate::RegisterSpec for ChDutySpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ch_duty::R`](R) reader structure"]
impl crate::Readable for ChDutySpec {}
#[doc = "`write(|w| ..)` method takes [`ch_duty::W`](W) writer structure"]
impl crate::Writable for ChDutySpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CH%s_DUTY to value 0"]
impl crate::Resettable for ChDutySpec {}
