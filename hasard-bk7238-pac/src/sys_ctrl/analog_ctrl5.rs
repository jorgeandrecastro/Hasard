#[doc = "Register `analog_ctrl5` reader"]
pub type R = crate::R<AnalogCtrl5Spec>;
#[doc = "Register `analog_ctrl5` writer"]
pub type W = crate::W<AnalogCtrl5Spec>;
#[doc = "Field `rosc_cal_interval` reader - "]
pub type RoscCalIntervalR = crate::FieldReader<u16>;
#[doc = "Field `rosc_cal_interval` writer - "]
pub type RoscCalIntervalW<'a, REG> = crate::FieldWriter<'a, REG, 10, u16>;
#[doc = "Field `rosc_cal_modify_intval` reader - "]
pub type RoscCalModifyIntvalR = crate::FieldReader;
#[doc = "Field `rosc_cal_modify_intval` writer - "]
pub type RoscCalModifyIntvalW<'a, REG> = crate::FieldWriter<'a, REG, 6>;
#[doc = "Field `rosc_cal_xtal` reader - "]
pub type RoscCalXtalR = crate::FieldReader;
#[doc = "Field `rosc_cal_xtal` writer - "]
pub type RoscCalXtalW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `rosc_trig_en_bit` reader - "]
pub type RoscTrigEnBitR = crate::BitReader;
#[doc = "Field `rosc_trig_en_bit` writer - "]
pub type RoscTrigEnBitW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:9"]
    #[inline(always)]
    pub fn rosc_cal_interval(&self) -> RoscCalIntervalR {
        RoscCalIntervalR::new((self.bits & 0x03ff) as u16)
    }
    #[doc = "Bits 10:15"]
    #[inline(always)]
    pub fn rosc_cal_modify_intval(&self) -> RoscCalModifyIntvalR {
        RoscCalModifyIntvalR::new(((self.bits >> 10) & 0x3f) as u8)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn rosc_cal_xtal(&self) -> RoscCalXtalR {
        RoscCalXtalR::new(((self.bits >> 16) & 0x0f) as u8)
    }
    #[doc = "Bit 29"]
    #[inline(always)]
    pub fn rosc_trig_en_bit(&self) -> RoscTrigEnBitR {
        RoscTrigEnBitR::new(((self.bits >> 29) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:9"]
    #[inline(always)]
    pub fn rosc_cal_interval(&mut self) -> RoscCalIntervalW<'_, AnalogCtrl5Spec> {
        RoscCalIntervalW::new(self, 0)
    }
    #[doc = "Bits 10:15"]
    #[inline(always)]
    pub fn rosc_cal_modify_intval(&mut self) -> RoscCalModifyIntvalW<'_, AnalogCtrl5Spec> {
        RoscCalModifyIntvalW::new(self, 10)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn rosc_cal_xtal(&mut self) -> RoscCalXtalW<'_, AnalogCtrl5Spec> {
        RoscCalXtalW::new(self, 16)
    }
    #[doc = "Bit 29"]
    #[inline(always)]
    pub fn rosc_trig_en_bit(&mut self) -> RoscTrigEnBitW<'_, AnalogCtrl5Spec> {
        RoscTrigEnBitW::new(self, 29)
    }
}
#[doc = "analog_ctrl5 register\n\nYou can [`read`](crate::Reg::read) this register and get [`analog_ctrl5::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`analog_ctrl5::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct AnalogCtrl5Spec;
impl crate::RegisterSpec for AnalogCtrl5Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`analog_ctrl5::R`](R) reader structure"]
impl crate::Readable for AnalogCtrl5Spec {}
#[doc = "`write(|w| ..)` method takes [`analog_ctrl5::W`](W) writer structure"]
impl crate::Writable for AnalogCtrl5Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets analog_ctrl5 to value 0"]
impl crate::Resettable for AnalogCtrl5Spec {}
