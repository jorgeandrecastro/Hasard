#[doc = "Register `bias` reader"]
pub type R = crate::R<BiasSpec>;
#[doc = "Register `bias` writer"]
pub type W = crate::W<BiasSpec>;
#[doc = "Field `bias_cal_trigger_bit` reader - "]
pub type BiasCalTriggerBitR = crate::BitReader;
#[doc = "Field `bias_cal_trigger_bit` writer - "]
pub type BiasCalTriggerBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `bias_cal_manual_bit` reader - "]
pub type BiasCalManualBitR = crate::BitReader;
#[doc = "Field `bias_cal_manual_bit` writer - "]
pub type BiasCalManualBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ldo_val_manual` reader - "]
pub type LdoValManualR = crate::FieldReader;
#[doc = "Field `ldo_val_manual` writer - "]
pub type LdoValManualW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Field `bias_cal_out` reader - "]
pub type BiasCalOutR = crate::FieldReader;
#[doc = "Field `bias_cal_out` writer - "]
pub type BiasCalOutW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn bias_cal_trigger_bit(&self) -> BiasCalTriggerBitR {
        BiasCalTriggerBitR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn bias_cal_manual_bit(&self) -> BiasCalManualBitR {
        BiasCalManualBitR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn ldo_val_manual(&self) -> LdoValManualR {
        LdoValManualR::new(((self.bits >> 8) & 0x1f) as u8)
    }
    #[doc = "Bits 16:20"]
    #[inline(always)]
    pub fn bias_cal_out(&self) -> BiasCalOutR {
        BiasCalOutR::new(((self.bits >> 16) & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn bias_cal_trigger_bit(&mut self) -> BiasCalTriggerBitW<'_, BiasSpec> {
        BiasCalTriggerBitW::new(self, 0)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn bias_cal_manual_bit(&mut self) -> BiasCalManualBitW<'_, BiasSpec> {
        BiasCalManualBitW::new(self, 4)
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn ldo_val_manual(&mut self) -> LdoValManualW<'_, BiasSpec> {
        LdoValManualW::new(self, 8)
    }
    #[doc = "Bits 16:20"]
    #[inline(always)]
    pub fn bias_cal_out(&mut self) -> BiasCalOutW<'_, BiasSpec> {
        BiasCalOutW::new(self, 16)
    }
}
#[doc = "bias register\n\nYou can [`read`](crate::Reg::read) this register and get [`bias::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bias::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct BiasSpec;
impl crate::RegisterSpec for BiasSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`bias::R`](R) reader structure"]
impl crate::Readable for BiasSpec {}
#[doc = "`write(|w| ..)` method takes [`bias::W`](W) writer structure"]
impl crate::Writable for BiasSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets bias to value 0"]
impl crate::Resettable for BiasSpec {}
