#[doc = "Register `pwm_mc0_ch1_thre` reader"]
pub type R = crate::R<PwmMc0Ch1ThreSpec>;
#[doc = "Register `pwm_mc0_ch1_thre` writer"]
pub type W = crate::W<PwmMc0Ch1ThreSpec>;
#[doc = "Field `pwm_ch1_threl` reader - "]
pub type PwmCh1ThrelR = crate::FieldReader<u16>;
#[doc = "Field `pwm_ch1_threl` writer - "]
pub type PwmCh1ThrelW<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
#[doc = "Field `pwm_ch1_threh` reader - "]
pub type PwmCh1ThrehR = crate::FieldReader<u16>;
#[doc = "Field `pwm_ch1_threh` writer - "]
pub type PwmCh1ThrehW<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
impl R {
    #[doc = "Bits 0:15"]
    #[inline(always)]
    pub fn pwm_ch1_threl(&self) -> PwmCh1ThrelR {
        PwmCh1ThrelR::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31"]
    #[inline(always)]
    pub fn pwm_ch1_threh(&self) -> PwmCh1ThrehR {
        PwmCh1ThrehR::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15"]
    #[inline(always)]
    pub fn pwm_ch1_threl(&mut self) -> PwmCh1ThrelW<'_, PwmMc0Ch1ThreSpec> {
        PwmCh1ThrelW::new(self, 0)
    }
    #[doc = "Bits 16:31"]
    #[inline(always)]
    pub fn pwm_ch1_threh(&mut self) -> PwmCh1ThrehW<'_, PwmMc0Ch1ThreSpec> {
        PwmCh1ThrehW::new(self, 16)
    }
}
#[doc = "pwm_mc0_ch1_thre (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`pwm_mc0_ch1_thre::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwm_mc0_ch1_thre::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PwmMc0Ch1ThreSpec;
impl crate::RegisterSpec for PwmMc0Ch1ThreSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pwm_mc0_ch1_thre::R`](R) reader structure"]
impl crate::Readable for PwmMc0Ch1ThreSpec {}
#[doc = "`write(|w| ..)` method takes [`pwm_mc0_ch1_thre::W`](W) writer structure"]
impl crate::Writable for PwmMc0Ch1ThreSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets pwm_mc0_ch1_thre to value 0"]
impl crate::Resettable for PwmMc0Ch1ThreSpec {}
