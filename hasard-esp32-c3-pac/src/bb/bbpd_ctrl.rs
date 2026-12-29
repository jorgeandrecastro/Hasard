#[doc = "Register `BBPD_CTRL` reader"]
pub type R = crate::R<BbpdCtrlSpec>;
#[doc = "Register `BBPD_CTRL` writer"]
pub type W = crate::W<BbpdCtrlSpec>;
#[doc = "Field `DC_EST_FORCE_PD` reader - "]
pub type DcEstForcePdR = crate::BitReader;
#[doc = "Field `DC_EST_FORCE_PD` writer - "]
pub type DcEstForcePdW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `DC_EST_FORCE_PU` reader - "]
pub type DcEstForcePuR = crate::BitReader;
#[doc = "Field `DC_EST_FORCE_PU` writer - "]
pub type DcEstForcePuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FFT_FORCE_PD` reader - "]
pub type FftForcePdR = crate::BitReader;
#[doc = "Field `FFT_FORCE_PD` writer - "]
pub type FftForcePdW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FFT_FORCE_PU` reader - "]
pub type FftForcePuR = crate::BitReader;
#[doc = "Field `FFT_FORCE_PU` writer - "]
pub type FftForcePuW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn dc_est_force_pd(&self) -> DcEstForcePdR {
        DcEstForcePdR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn dc_est_force_pu(&self) -> DcEstForcePuR {
        DcEstForcePuR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn fft_force_pd(&self) -> FftForcePdR {
        FftForcePdR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn fft_force_pu(&self) -> FftForcePuR {
        FftForcePuR::new(((self.bits >> 3) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn dc_est_force_pd(&mut self) -> DcEstForcePdW<'_, BbpdCtrlSpec> {
        DcEstForcePdW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn dc_est_force_pu(&mut self) -> DcEstForcePuW<'_, BbpdCtrlSpec> {
        DcEstForcePuW::new(self, 1)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn fft_force_pd(&mut self) -> FftForcePdW<'_, BbpdCtrlSpec> {
        FftForcePdW::new(self, 2)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn fft_force_pu(&mut self) -> FftForcePuW<'_, BbpdCtrlSpec> {
        FftForcePuW::new(self, 3)
    }
}
#[doc = "Baseband control register\n\nYou can [`read`](crate::Reg::read) this register and get [`bbpd_ctrl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bbpd_ctrl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct BbpdCtrlSpec;
impl crate::RegisterSpec for BbpdCtrlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`bbpd_ctrl::R`](R) reader structure"]
impl crate::Readable for BbpdCtrlSpec {}
#[doc = "`write(|w| ..)` method takes [`bbpd_ctrl::W`](W) writer structure"]
impl crate::Writable for BbpdCtrlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets BBPD_CTRL to value 0"]
impl crate::Resettable for BbpdCtrlSpec {}
