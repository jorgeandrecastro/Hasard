#[doc = "Register `SENSOR_CTRL` reader"]
pub type R = crate::R<SensorCtrlSpec>;
#[doc = "Register `SENSOR_CTRL` writer"]
pub type W = crate::W<SensorCtrlSpec>;
#[doc = "Field `SAR2_PWDET_CCT` reader - reg_sar2_pwdet_cct"]
pub type Sar2PwdetCctR = crate::FieldReader;
#[doc = "Field `SAR2_PWDET_CCT` writer - reg_sar2_pwdet_cct"]
pub type Sar2PwdetCctW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `FORCE_XPD_SAR` reader - force power up SAR"]
pub type ForceXpdSarR = crate::FieldReader;
#[doc = "Field `FORCE_XPD_SAR` writer - force power up SAR"]
pub type ForceXpdSarW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bits 27:29 - reg_sar2_pwdet_cct"]
    #[inline(always)]
    pub fn sar2_pwdet_cct(&self) -> Sar2PwdetCctR {
        Sar2PwdetCctR::new(((self.bits >> 27) & 7) as u8)
    }
    #[doc = "Bits 30:31 - force power up SAR"]
    #[inline(always)]
    pub fn force_xpd_sar(&self) -> ForceXpdSarR {
        ForceXpdSarR::new(((self.bits >> 30) & 3) as u8)
    }
}
impl W {
    #[doc = "Bits 27:29 - reg_sar2_pwdet_cct"]
    #[inline(always)]
    pub fn sar2_pwdet_cct(&mut self) -> Sar2PwdetCctW<'_, SensorCtrlSpec> {
        Sar2PwdetCctW::new(self, 27)
    }
    #[doc = "Bits 30:31 - force power up SAR"]
    #[inline(always)]
    pub fn force_xpd_sar(&mut self) -> ForceXpdSarW<'_, SensorCtrlSpec> {
        ForceXpdSarW::new(self, 30)
    }
}
#[doc = "rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`sensor_ctrl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`sensor_ctrl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SensorCtrlSpec;
impl crate::RegisterSpec for SensorCtrlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`sensor_ctrl::R`](R) reader structure"]
impl crate::Readable for SensorCtrlSpec {}
#[doc = "`write(|w| ..)` method takes [`sensor_ctrl::W`](W) writer structure"]
impl crate::Writable for SensorCtrlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets SENSOR_CTRL to value 0"]
impl crate::Resettable for SensorCtrlSpec {}
