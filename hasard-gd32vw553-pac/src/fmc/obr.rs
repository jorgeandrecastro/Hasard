#[doc = "Register `obr` reader"]
pub type R = crate::R<ObrSpec>;
#[doc = "Register `obr` writer"]
pub type W = crate::W<ObrSpec>;
#[doc = "Field `spc` reader - < option bytes security protection code"]
pub type SpcR = crate::FieldReader;
#[doc = "Field `spc` writer - < option bytes security protection code"]
pub type SpcW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `nwdg_hw` reader - < option bytes NWDG_HW, watchdog status function"]
pub type NwdgHwR = crate::BitReader;
#[doc = "Field `nwdg_hw` writer - < option bytes NWDG_HW, watchdog status function"]
pub type NwdgHwW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `nrst_stdby` reader - < option bytes NRST_STDBY, no reset generated when entering Standby mode"]
pub type NrstStdbyR = crate::BitReader;
#[doc = "Field `nrst_stdby` writer - < option bytes NRST_STDBY, no reset generated when entering Standby mode"]
pub type NrstStdbyW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `nsrt_dpslp` reader - < option bytes NRST_DPSLP, no reset generated when entering Deepsleep mode"]
pub type NsrtDpslpR = crate::BitReader;
#[doc = "Field `nsrt_dpslp` writer - < option bytes NRST_DPSLP, no reset generated when entering Deepsleep mode"]
pub type NsrtDpslpW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `sram1_rst` reader - < option bytes SRAM1 erase when system reset"]
pub type Sram1RstR = crate::BitReader;
#[doc = "Field `sram1_rst` writer - < option bytes SRAM1 erase when system reset"]
pub type Sram1RstW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:7 - < option bytes security protection code"]
    #[inline(always)]
    pub fn spc(&self) -> SpcR {
        SpcR::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bit 9 - < option bytes NWDG_HW, watchdog status function"]
    #[inline(always)]
    pub fn nwdg_hw(&self) -> NwdgHwR {
        NwdgHwR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - < option bytes NRST_STDBY, no reset generated when entering Standby mode"]
    #[inline(always)]
    pub fn nrst_stdby(&self) -> NrstStdbyR {
        NrstStdbyR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - < option bytes NRST_DPSLP, no reset generated when entering Deepsleep mode"]
    #[inline(always)]
    pub fn nsrt_dpslp(&self) -> NsrtDpslpR {
        NsrtDpslpR::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - < option bytes SRAM1 erase when system reset"]
    #[inline(always)]
    pub fn sram1_rst(&self) -> Sram1RstR {
        Sram1RstR::new(((self.bits >> 12) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:7 - < option bytes security protection code"]
    #[inline(always)]
    pub fn spc(&mut self) -> SpcW<'_, ObrSpec> {
        SpcW::new(self, 0)
    }
    #[doc = "Bit 9 - < option bytes NWDG_HW, watchdog status function"]
    #[inline(always)]
    pub fn nwdg_hw(&mut self) -> NwdgHwW<'_, ObrSpec> {
        NwdgHwW::new(self, 9)
    }
    #[doc = "Bit 10 - < option bytes NRST_STDBY, no reset generated when entering Standby mode"]
    #[inline(always)]
    pub fn nrst_stdby(&mut self) -> NrstStdbyW<'_, ObrSpec> {
        NrstStdbyW::new(self, 10)
    }
    #[doc = "Bit 11 - < option bytes NRST_DPSLP, no reset generated when entering Deepsleep mode"]
    #[inline(always)]
    pub fn nsrt_dpslp(&mut self) -> NsrtDpslpW<'_, ObrSpec> {
        NsrtDpslpW::new(self, 11)
    }
    #[doc = "Bit 12 - < option bytes SRAM1 erase when system reset"]
    #[inline(always)]
    pub fn sram1_rst(&mut self) -> Sram1RstW<'_, ObrSpec> {
        Sram1RstW::new(self, 12)
    }
}
#[doc = "< FMC option byte register\n\nYou can [`read`](crate::Reg::read) this register and get [`obr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`obr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ObrSpec;
impl crate::RegisterSpec for ObrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`obr::R`](R) reader structure"]
impl crate::Readable for ObrSpec {}
#[doc = "`write(|w| ..)` method takes [`obr::W`](W) writer structure"]
impl crate::Writable for ObrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets obr to value 0"]
impl crate::Resettable for ObrSpec {}
