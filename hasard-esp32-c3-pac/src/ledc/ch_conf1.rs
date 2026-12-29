#[doc = "Register `CH%s_CONF1` reader"]
pub type R = crate::R<ChConf1Spec>;
#[doc = "Register `CH%s_CONF1` writer"]
pub type W = crate::W<ChConf1Spec>;
#[doc = "Field `DUTY_SCALE` reader - reg_duty_scale_lsch0."]
pub type DutyScaleR = crate::FieldReader<u16>;
#[doc = "Field `DUTY_SCALE` writer - reg_duty_scale_lsch0."]
pub type DutyScaleW<'a, REG> = crate::FieldWriter<'a, REG, 10, u16>;
#[doc = "Field `DUTY_CYCLE` reader - reg_duty_cycle_lsch0."]
pub type DutyCycleR = crate::FieldReader<u16>;
#[doc = "Field `DUTY_CYCLE` writer - reg_duty_cycle_lsch0."]
pub type DutyCycleW<'a, REG> = crate::FieldWriter<'a, REG, 10, u16>;
#[doc = "Field `DUTY_NUM` reader - reg_duty_num_lsch0."]
pub type DutyNumR = crate::FieldReader<u16>;
#[doc = "Field `DUTY_NUM` writer - reg_duty_num_lsch0."]
pub type DutyNumW<'a, REG> = crate::FieldWriter<'a, REG, 10, u16>;
#[doc = "Field `DUTY_INC` reader - reg_duty_inc_lsch0."]
pub type DutyIncR = crate::BitReader;
#[doc = "Field `DUTY_INC` writer - reg_duty_inc_lsch0."]
pub type DutyIncW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `DUTY_START` reader - reg_duty_start_lsch0."]
pub type DutyStartR = crate::BitReader;
#[doc = "Field `DUTY_START` writer - reg_duty_start_lsch0."]
pub type DutyStartW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:9 - reg_duty_scale_lsch0."]
    #[inline(always)]
    pub fn duty_scale(&self) -> DutyScaleR {
        DutyScaleR::new((self.bits & 0x03ff) as u16)
    }
    #[doc = "Bits 10:19 - reg_duty_cycle_lsch0."]
    #[inline(always)]
    pub fn duty_cycle(&self) -> DutyCycleR {
        DutyCycleR::new(((self.bits >> 10) & 0x03ff) as u16)
    }
    #[doc = "Bits 20:29 - reg_duty_num_lsch0."]
    #[inline(always)]
    pub fn duty_num(&self) -> DutyNumR {
        DutyNumR::new(((self.bits >> 20) & 0x03ff) as u16)
    }
    #[doc = "Bit 30 - reg_duty_inc_lsch0."]
    #[inline(always)]
    pub fn duty_inc(&self) -> DutyIncR {
        DutyIncR::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - reg_duty_start_lsch0."]
    #[inline(always)]
    pub fn duty_start(&self) -> DutyStartR {
        DutyStartR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:9 - reg_duty_scale_lsch0."]
    #[inline(always)]
    pub fn duty_scale(&mut self) -> DutyScaleW<'_, ChConf1Spec> {
        DutyScaleW::new(self, 0)
    }
    #[doc = "Bits 10:19 - reg_duty_cycle_lsch0."]
    #[inline(always)]
    pub fn duty_cycle(&mut self) -> DutyCycleW<'_, ChConf1Spec> {
        DutyCycleW::new(self, 10)
    }
    #[doc = "Bits 20:29 - reg_duty_num_lsch0."]
    #[inline(always)]
    pub fn duty_num(&mut self) -> DutyNumW<'_, ChConf1Spec> {
        DutyNumW::new(self, 20)
    }
    #[doc = "Bit 30 - reg_duty_inc_lsch0."]
    #[inline(always)]
    pub fn duty_inc(&mut self) -> DutyIncW<'_, ChConf1Spec> {
        DutyIncW::new(self, 30)
    }
    #[doc = "Bit 31 - reg_duty_start_lsch0."]
    #[inline(always)]
    pub fn duty_start(&mut self) -> DutyStartW<'_, ChConf1Spec> {
        DutyStartW::new(self, 31)
    }
}
#[doc = "LEDC_LSCH%s_CONF1.\n\nYou can [`read`](crate::Reg::read) this register and get [`ch_conf1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ch_conf1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ChConf1Spec;
impl crate::RegisterSpec for ChConf1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ch_conf1::R`](R) reader structure"]
impl crate::Readable for ChConf1Spec {}
#[doc = "`write(|w| ..)` method takes [`ch_conf1::W`](W) writer structure"]
impl crate::Writable for ChConf1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CH%s_CONF1 to value 0x4000_0000"]
impl crate::Resettable for ChConf1Spec {
    const RESET_VALUE: u32 = 0x4000_0000;
}
