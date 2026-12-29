#[doc = "Register `RTC_CNTL` reader"]
pub type R = crate::R<RtcCntlSpec>;
#[doc = "Register `RTC_CNTL` writer"]
pub type W = crate::W<RtcCntlSpec>;
#[doc = "Field `DIG_REG_CAL_EN` reader - software enable digital regulator cali"]
pub type DigRegCalEnR = crate::BitReader;
#[doc = "Field `DIG_REG_CAL_EN` writer - software enable digital regulator cali"]
pub type DigRegCalEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SCK_DCAP` reader - SCK_DCAP"]
pub type SckDcapR = crate::FieldReader;
#[doc = "Field `SCK_DCAP` writer - SCK_DCAP"]
pub type SckDcapW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `DBOOST_FORCE_PD` reader - RTC_DBOOST force power down"]
pub type DboostForcePdR = crate::BitReader;
#[doc = "Field `DBOOST_FORCE_PD` writer - RTC_DBOOST force power down"]
pub type DboostForcePdW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `DBOOST_FORCE_PU` reader - RTC_DBOOST force power up"]
pub type DboostForcePuR = crate::BitReader;
#[doc = "Field `DBOOST_FORCE_PU` writer - RTC_DBOOST force power up"]
pub type DboostForcePuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `REGULATOR_FORCE_PD` reader - RTC_REG force power down (for RTC_REG power down means decrease the voltage to 0.8v or lower )"]
pub type RegulatorForcePdR = crate::BitReader;
#[doc = "Field `REGULATOR_FORCE_PD` writer - RTC_REG force power down (for RTC_REG power down means decrease the voltage to 0.8v or lower )"]
pub type RegulatorForcePdW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `REGULATOR_FORCE_PU` reader - RTC_REG force power up"]
pub type RegulatorForcePuR = crate::BitReader;
#[doc = "Field `REGULATOR_FORCE_PU` writer - RTC_REG force power up"]
pub type RegulatorForcePuW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 7 - software enable digital regulator cali"]
    #[inline(always)]
    pub fn dig_reg_cal_en(&self) -> DigRegCalEnR {
        DigRegCalEnR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bits 14:21 - SCK_DCAP"]
    #[inline(always)]
    pub fn sck_dcap(&self) -> SckDcapR {
        SckDcapR::new(((self.bits >> 14) & 0xff) as u8)
    }
    #[doc = "Bit 28 - RTC_DBOOST force power down"]
    #[inline(always)]
    pub fn dboost_force_pd(&self) -> DboostForcePdR {
        DboostForcePdR::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - RTC_DBOOST force power up"]
    #[inline(always)]
    pub fn dboost_force_pu(&self) -> DboostForcePuR {
        DboostForcePuR::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - RTC_REG force power down (for RTC_REG power down means decrease the voltage to 0.8v or lower )"]
    #[inline(always)]
    pub fn regulator_force_pd(&self) -> RegulatorForcePdR {
        RegulatorForcePdR::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - RTC_REG force power up"]
    #[inline(always)]
    pub fn regulator_force_pu(&self) -> RegulatorForcePuR {
        RegulatorForcePuR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 7 - software enable digital regulator cali"]
    #[inline(always)]
    pub fn dig_reg_cal_en(&mut self) -> DigRegCalEnW<'_, RtcCntlSpec> {
        DigRegCalEnW::new(self, 7)
    }
    #[doc = "Bits 14:21 - SCK_DCAP"]
    #[inline(always)]
    pub fn sck_dcap(&mut self) -> SckDcapW<'_, RtcCntlSpec> {
        SckDcapW::new(self, 14)
    }
    #[doc = "Bit 28 - RTC_DBOOST force power down"]
    #[inline(always)]
    pub fn dboost_force_pd(&mut self) -> DboostForcePdW<'_, RtcCntlSpec> {
        DboostForcePdW::new(self, 28)
    }
    #[doc = "Bit 29 - RTC_DBOOST force power up"]
    #[inline(always)]
    pub fn dboost_force_pu(&mut self) -> DboostForcePuW<'_, RtcCntlSpec> {
        DboostForcePuW::new(self, 29)
    }
    #[doc = "Bit 30 - RTC_REG force power down (for RTC_REG power down means decrease the voltage to 0.8v or lower )"]
    #[inline(always)]
    pub fn regulator_force_pd(&mut self) -> RegulatorForcePdW<'_, RtcCntlSpec> {
        RegulatorForcePdW::new(self, 30)
    }
    #[doc = "Bit 31 - RTC_REG force power up"]
    #[inline(always)]
    pub fn regulator_force_pu(&mut self) -> RegulatorForcePuW<'_, RtcCntlSpec> {
        RegulatorForcePuW::new(self, 31)
    }
}
#[doc = "rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`rtc_cntl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rtc_cntl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RtcCntlSpec;
impl crate::RegisterSpec for RtcCntlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rtc_cntl::R`](R) reader structure"]
impl crate::Readable for RtcCntlSpec {}
#[doc = "`write(|w| ..)` method takes [`rtc_cntl::W`](W) writer structure"]
impl crate::Writable for RtcCntlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets RTC_CNTL to value 0xa000_0000"]
impl crate::Resettable for RtcCntlSpec {
    const RESET_VALUE: u32 = 0xa000_0000;
}
