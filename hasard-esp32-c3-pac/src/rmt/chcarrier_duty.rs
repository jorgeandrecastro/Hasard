#[doc = "Register `CH%sCARRIER_DUTY` reader"]
pub type R = crate::R<ChcarrierDutySpec>;
#[doc = "Register `CH%sCARRIER_DUTY` writer"]
pub type W = crate::W<ChcarrierDutySpec>;
#[doc = "Field `CARRIER_LOW` reader - reg_carrier_low_ch0."]
pub type CarrierLowR = crate::FieldReader<u16>;
#[doc = "Field `CARRIER_LOW` writer - reg_carrier_low_ch0."]
pub type CarrierLowW<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
#[doc = "Field `CARRIER_HIGH` reader - reg_carrier_high_ch0."]
pub type CarrierHighR = crate::FieldReader<u16>;
#[doc = "Field `CARRIER_HIGH` writer - reg_carrier_high_ch0."]
pub type CarrierHighW<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
impl R {
    #[doc = "Bits 0:15 - reg_carrier_low_ch0."]
    #[inline(always)]
    pub fn carrier_low(&self) -> CarrierLowR {
        CarrierLowR::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31 - reg_carrier_high_ch0."]
    #[inline(always)]
    pub fn carrier_high(&self) -> CarrierHighR {
        CarrierHighR::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15 - reg_carrier_low_ch0."]
    #[inline(always)]
    pub fn carrier_low(&mut self) -> CarrierLowW<'_, ChcarrierDutySpec> {
        CarrierLowW::new(self, 0)
    }
    #[doc = "Bits 16:31 - reg_carrier_high_ch0."]
    #[inline(always)]
    pub fn carrier_high(&mut self) -> CarrierHighW<'_, ChcarrierDutySpec> {
        CarrierHighW::new(self, 16)
    }
}
#[doc = "RMT_CH%sCARRIER_DUTY_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`chcarrier_duty::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`chcarrier_duty::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ChcarrierDutySpec;
impl crate::RegisterSpec for ChcarrierDutySpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`chcarrier_duty::R`](R) reader structure"]
impl crate::Readable for ChcarrierDutySpec {}
#[doc = "`write(|w| ..)` method takes [`chcarrier_duty::W`](W) writer structure"]
impl crate::Writable for ChcarrierDutySpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CH%sCARRIER_DUTY to value 0x0040_0040"]
impl crate::Resettable for ChcarrierDutySpec {
    const RESET_VALUE: u32 = 0x0040_0040;
}
