#[doc = "Register `SDIO_CONF` reader"]
pub type R = crate::R<SdioConfSpec>;
#[doc = "Register `SDIO_CONF` writer"]
pub type W = crate::W<SdioConfSpec>;
#[doc = "Field `SDIO_TIMER_TARGET` reader - timer count to apply reg_sdio_dcap after sdio power on"]
pub type SdioTimerTargetR = crate::FieldReader;
#[doc = "Field `SDIO_TIMER_TARGET` writer - timer count to apply reg_sdio_dcap after sdio power on"]
pub type SdioTimerTargetW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `SDIO_DTHDRV` reader - Tieh = 1 mode drive ability. Initially set to 0 to limit charge current"]
pub type SdioDthdrvR = crate::FieldReader;
#[doc = "Field `SDIO_DTHDRV` writer - Tieh = 1 mode drive ability. Initially set to 0 to limit charge current"]
pub type SdioDthdrvW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `SDIO_DCAP` reader - ability to prevent LDO from overshoot"]
pub type SdioDcapR = crate::FieldReader;
#[doc = "Field `SDIO_DCAP` writer - ability to prevent LDO from overshoot"]
pub type SdioDcapW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `SDIO_INITI` reader - add resistor from ldo output to ground. 0: no res"]
pub type SdioInitiR = crate::FieldReader;
#[doc = "Field `SDIO_INITI` writer - add resistor from ldo output to ground. 0: no res"]
pub type SdioInitiW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `SDIO_EN_INITI` reader - 0 to set init\\[1:0\\]=0"]
pub type SdioEnInitiR = crate::BitReader;
#[doc = "Field `SDIO_EN_INITI` writer - 0 to set init\\[1:0\\]=0"]
pub type SdioEnInitiW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SDIO_DCURLIM` reader - tune current limit threshold when tieh = 0. About 800mA/(8+d)"]
pub type SdioDcurlimR = crate::FieldReader;
#[doc = "Field `SDIO_DCURLIM` writer - tune current limit threshold when tieh = 0. About 800mA/(8+d)"]
pub type SdioDcurlimW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `SDIO_MODECURLIM` reader - select current limit mode"]
pub type SdioModecurlimR = crate::BitReader;
#[doc = "Field `SDIO_MODECURLIM` writer - select current limit mode"]
pub type SdioModecurlimW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SDIO_ENCURLIM` reader - enable current limit"]
pub type SdioEncurlimR = crate::BitReader;
#[doc = "Field `SDIO_ENCURLIM` writer - enable current limit"]
pub type SdioEncurlimW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SDIO_REG_PD_EN` reader - power down SDIO_REG in sleep. Only active when reg_sdio_force = 0"]
pub type SdioRegPdEnR = crate::BitReader;
#[doc = "Field `SDIO_REG_PD_EN` writer - power down SDIO_REG in sleep. Only active when reg_sdio_force = 0"]
pub type SdioRegPdEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SDIO_FORCE` reader - 1: use SW option to control SDIO_REG"]
pub type SdioForceR = crate::BitReader;
#[doc = "Field `SDIO_FORCE` writer - 1: use SW option to control SDIO_REG"]
pub type SdioForceW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SDIO_TIEH` reader - SW option for SDIO_TIEH. Only active when reg_sdio_force = 1"]
pub type SdioTiehR = crate::BitReader;
#[doc = "Field `SDIO_TIEH` writer - SW option for SDIO_TIEH. Only active when reg_sdio_force = 1"]
pub type SdioTiehW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `_1P8_READY` reader - read only register for REG1P8_READY"]
pub type _1p8ReadyR = crate::BitReader;
#[doc = "Field `DREFL_SDIO` reader - SW option for DREFL_SDIO. Only active when reg_sdio_force = 1"]
pub type DreflSdioR = crate::FieldReader;
#[doc = "Field `DREFL_SDIO` writer - SW option for DREFL_SDIO. Only active when reg_sdio_force = 1"]
pub type DreflSdioW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `DREFM_SDIO` reader - SW option for DREFM_SDIO. Only active when reg_sdio_force = 1"]
pub type DrefmSdioR = crate::FieldReader;
#[doc = "Field `DREFM_SDIO` writer - SW option for DREFM_SDIO. Only active when reg_sdio_force = 1"]
pub type DrefmSdioW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `DREFH_SDIO` reader - SW option for DREFH_SDIO. Only active when reg_sdio_force = 1"]
pub type DrefhSdioR = crate::FieldReader;
#[doc = "Field `DREFH_SDIO` writer - SW option for DREFH_SDIO. Only active when reg_sdio_force = 1"]
pub type DrefhSdioW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `XPD_SDIO` reader - "]
pub type XpdSdioR = crate::BitReader;
#[doc = "Field `XPD_SDIO` writer - "]
pub type XpdSdioW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:7 - timer count to apply reg_sdio_dcap after sdio power on"]
    #[inline(always)]
    pub fn sdio_timer_target(&self) -> SdioTimerTargetR {
        SdioTimerTargetR::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 9:10 - Tieh = 1 mode drive ability. Initially set to 0 to limit charge current"]
    #[inline(always)]
    pub fn sdio_dthdrv(&self) -> SdioDthdrvR {
        SdioDthdrvR::new(((self.bits >> 9) & 3) as u8)
    }
    #[doc = "Bits 11:12 - ability to prevent LDO from overshoot"]
    #[inline(always)]
    pub fn sdio_dcap(&self) -> SdioDcapR {
        SdioDcapR::new(((self.bits >> 11) & 3) as u8)
    }
    #[doc = "Bits 13:14 - add resistor from ldo output to ground. 0: no res"]
    #[inline(always)]
    pub fn sdio_initi(&self) -> SdioInitiR {
        SdioInitiR::new(((self.bits >> 13) & 3) as u8)
    }
    #[doc = "Bit 15 - 0 to set init\\[1:0\\]=0"]
    #[inline(always)]
    pub fn sdio_en_initi(&self) -> SdioEnInitiR {
        SdioEnInitiR::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bits 16:18 - tune current limit threshold when tieh = 0. About 800mA/(8+d)"]
    #[inline(always)]
    pub fn sdio_dcurlim(&self) -> SdioDcurlimR {
        SdioDcurlimR::new(((self.bits >> 16) & 7) as u8)
    }
    #[doc = "Bit 19 - select current limit mode"]
    #[inline(always)]
    pub fn sdio_modecurlim(&self) -> SdioModecurlimR {
        SdioModecurlimR::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - enable current limit"]
    #[inline(always)]
    pub fn sdio_encurlim(&self) -> SdioEncurlimR {
        SdioEncurlimR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - power down SDIO_REG in sleep. Only active when reg_sdio_force = 0"]
    #[inline(always)]
    pub fn sdio_reg_pd_en(&self) -> SdioRegPdEnR {
        SdioRegPdEnR::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - 1: use SW option to control SDIO_REG"]
    #[inline(always)]
    pub fn sdio_force(&self) -> SdioForceR {
        SdioForceR::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - SW option for SDIO_TIEH. Only active when reg_sdio_force = 1"]
    #[inline(always)]
    pub fn sdio_tieh(&self) -> SdioTiehR {
        SdioTiehR::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - read only register for REG1P8_READY"]
    #[inline(always)]
    pub fn _1p8_ready(&self) -> _1p8ReadyR {
        _1p8ReadyR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bits 25:26 - SW option for DREFL_SDIO. Only active when reg_sdio_force = 1"]
    #[inline(always)]
    pub fn drefl_sdio(&self) -> DreflSdioR {
        DreflSdioR::new(((self.bits >> 25) & 3) as u8)
    }
    #[doc = "Bits 27:28 - SW option for DREFM_SDIO. Only active when reg_sdio_force = 1"]
    #[inline(always)]
    pub fn drefm_sdio(&self) -> DrefmSdioR {
        DrefmSdioR::new(((self.bits >> 27) & 3) as u8)
    }
    #[doc = "Bits 29:30 - SW option for DREFH_SDIO. Only active when reg_sdio_force = 1"]
    #[inline(always)]
    pub fn drefh_sdio(&self) -> DrefhSdioR {
        DrefhSdioR::new(((self.bits >> 29) & 3) as u8)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn xpd_sdio(&self) -> XpdSdioR {
        XpdSdioR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:7 - timer count to apply reg_sdio_dcap after sdio power on"]
    #[inline(always)]
    pub fn sdio_timer_target(&mut self) -> SdioTimerTargetW<'_, SdioConfSpec> {
        SdioTimerTargetW::new(self, 0)
    }
    #[doc = "Bits 9:10 - Tieh = 1 mode drive ability. Initially set to 0 to limit charge current"]
    #[inline(always)]
    pub fn sdio_dthdrv(&mut self) -> SdioDthdrvW<'_, SdioConfSpec> {
        SdioDthdrvW::new(self, 9)
    }
    #[doc = "Bits 11:12 - ability to prevent LDO from overshoot"]
    #[inline(always)]
    pub fn sdio_dcap(&mut self) -> SdioDcapW<'_, SdioConfSpec> {
        SdioDcapW::new(self, 11)
    }
    #[doc = "Bits 13:14 - add resistor from ldo output to ground. 0: no res"]
    #[inline(always)]
    pub fn sdio_initi(&mut self) -> SdioInitiW<'_, SdioConfSpec> {
        SdioInitiW::new(self, 13)
    }
    #[doc = "Bit 15 - 0 to set init\\[1:0\\]=0"]
    #[inline(always)]
    pub fn sdio_en_initi(&mut self) -> SdioEnInitiW<'_, SdioConfSpec> {
        SdioEnInitiW::new(self, 15)
    }
    #[doc = "Bits 16:18 - tune current limit threshold when tieh = 0. About 800mA/(8+d)"]
    #[inline(always)]
    pub fn sdio_dcurlim(&mut self) -> SdioDcurlimW<'_, SdioConfSpec> {
        SdioDcurlimW::new(self, 16)
    }
    #[doc = "Bit 19 - select current limit mode"]
    #[inline(always)]
    pub fn sdio_modecurlim(&mut self) -> SdioModecurlimW<'_, SdioConfSpec> {
        SdioModecurlimW::new(self, 19)
    }
    #[doc = "Bit 20 - enable current limit"]
    #[inline(always)]
    pub fn sdio_encurlim(&mut self) -> SdioEncurlimW<'_, SdioConfSpec> {
        SdioEncurlimW::new(self, 20)
    }
    #[doc = "Bit 21 - power down SDIO_REG in sleep. Only active when reg_sdio_force = 0"]
    #[inline(always)]
    pub fn sdio_reg_pd_en(&mut self) -> SdioRegPdEnW<'_, SdioConfSpec> {
        SdioRegPdEnW::new(self, 21)
    }
    #[doc = "Bit 22 - 1: use SW option to control SDIO_REG"]
    #[inline(always)]
    pub fn sdio_force(&mut self) -> SdioForceW<'_, SdioConfSpec> {
        SdioForceW::new(self, 22)
    }
    #[doc = "Bit 23 - SW option for SDIO_TIEH. Only active when reg_sdio_force = 1"]
    #[inline(always)]
    pub fn sdio_tieh(&mut self) -> SdioTiehW<'_, SdioConfSpec> {
        SdioTiehW::new(self, 23)
    }
    #[doc = "Bits 25:26 - SW option for DREFL_SDIO. Only active when reg_sdio_force = 1"]
    #[inline(always)]
    pub fn drefl_sdio(&mut self) -> DreflSdioW<'_, SdioConfSpec> {
        DreflSdioW::new(self, 25)
    }
    #[doc = "Bits 27:28 - SW option for DREFM_SDIO. Only active when reg_sdio_force = 1"]
    #[inline(always)]
    pub fn drefm_sdio(&mut self) -> DrefmSdioW<'_, SdioConfSpec> {
        DrefmSdioW::new(self, 27)
    }
    #[doc = "Bits 29:30 - SW option for DREFH_SDIO. Only active when reg_sdio_force = 1"]
    #[inline(always)]
    pub fn drefh_sdio(&mut self) -> DrefhSdioW<'_, SdioConfSpec> {
        DrefhSdioW::new(self, 29)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn xpd_sdio(&mut self) -> XpdSdioW<'_, SdioConfSpec> {
        XpdSdioW::new(self, 31)
    }
}
#[doc = "rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`sdio_conf::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`sdio_conf::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SdioConfSpec;
impl crate::RegisterSpec for SdioConfSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`sdio_conf::R`](R) reader structure"]
impl crate::Readable for SdioConfSpec {}
#[doc = "`write(|w| ..)` method takes [`sdio_conf::W`](W) writer structure"]
impl crate::Writable for SdioConfSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets SDIO_CONF to value 0x0ab0_be0a"]
impl crate::Resettable for SdioConfSpec {
    const RESET_VALUE: u32 = 0x0ab0_be0a;
}
