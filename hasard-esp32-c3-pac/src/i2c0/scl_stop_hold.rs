#[doc = "Register `SCL_STOP_HOLD` reader"]
pub type R = crate::R<SclStopHoldSpec>;
#[doc = "Register `SCL_STOP_HOLD` writer"]
pub type W = crate::W<SclStopHoldSpec>;
#[doc = "Field `TIME` reader - reg_scl_stop_hold_time"]
pub type TimeR = crate::FieldReader<u16>;
#[doc = "Field `TIME` writer - reg_scl_stop_hold_time"]
pub type TimeW<'a, REG> = crate::FieldWriter<'a, REG, 9, u16>;
impl R {
    #[doc = "Bits 0:8 - reg_scl_stop_hold_time"]
    #[inline(always)]
    pub fn time(&self) -> TimeR {
        TimeR::new((self.bits & 0x01ff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:8 - reg_scl_stop_hold_time"]
    #[inline(always)]
    pub fn time(&mut self) -> TimeW<'_, SclStopHoldSpec> {
        TimeW::new(self, 0)
    }
}
#[doc = "I2C_SCL_STOP_HOLD_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`scl_stop_hold::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`scl_stop_hold::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SclStopHoldSpec;
impl crate::RegisterSpec for SclStopHoldSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`scl_stop_hold::R`](R) reader structure"]
impl crate::Readable for SclStopHoldSpec {}
#[doc = "`write(|w| ..)` method takes [`scl_stop_hold::W`](W) writer structure"]
impl crate::Writable for SclStopHoldSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets SCL_STOP_HOLD to value 0x08"]
impl crate::Resettable for SclStopHoldSpec {
    const RESET_VALUE: u32 = 0x08;
}
