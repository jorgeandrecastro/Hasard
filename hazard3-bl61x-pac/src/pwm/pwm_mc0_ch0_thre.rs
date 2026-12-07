#[doc = "Register `pwm_mc0_ch0_thre` reader"]
pub type R = crate::R<PwmMc0Ch0ThreSpec>;
#[doc = "Register `pwm_mc0_ch0_thre` writer"]
pub type W = crate::W<PwmMc0Ch0ThreSpec>;
#[doc = "Field `pwm_ch0_threl` reader - "]
pub type PwmCh0ThrelR = crate::FieldReader<u16>;
#[doc = "Field `pwm_ch0_threl` writer - "]
pub type PwmCh0ThrelW<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
#[doc = "Field `pwm_ch0_threh` reader - "]
pub type PwmCh0ThrehR = crate::FieldReader<u16>;
#[doc = "Field `pwm_ch0_threh` writer - "]
pub type PwmCh0ThrehW<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
impl R {
    #[doc = "Bits 0:15"]
    #[inline(always)]
    pub fn pwm_ch0_threl(&self) -> PwmCh0ThrelR {
        PwmCh0ThrelR::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31"]
    #[inline(always)]
    pub fn pwm_ch0_threh(&self) -> PwmCh0ThrehR {
        PwmCh0ThrehR::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15"]
    #[inline(always)]
    pub fn pwm_ch0_threl(&mut self) -> PwmCh0ThrelW<'_, PwmMc0Ch0ThreSpec> {
        PwmCh0ThrelW::new(self, 0)
    }
    #[doc = "Bits 16:31"]
    #[inline(always)]
    pub fn pwm_ch0_threh(&mut self) -> PwmCh0ThrehW<'_, PwmMc0Ch0ThreSpec> {
        PwmCh0ThrehW::new(self, 16)
    }
}
#[doc = "pwm_mc0_ch0_thre (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`pwm_mc0_ch0_thre::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwm_mc0_ch0_thre::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PwmMc0Ch0ThreSpec;
impl crate::RegisterSpec for PwmMc0Ch0ThreSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pwm_mc0_ch0_thre::R`](R) reader structure"]
impl crate::Readable for PwmMc0Ch0ThreSpec {}
#[doc = "`write(|w| ..)` method takes [`pwm_mc0_ch0_thre::W`](W) writer structure"]
impl crate::Writable for PwmMc0Ch0ThreSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets pwm_mc0_ch0_thre to value 0"]
impl crate::Resettable for PwmMc0Ch0ThreSpec {}
