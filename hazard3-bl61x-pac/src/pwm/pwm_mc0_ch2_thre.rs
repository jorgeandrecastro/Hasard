#[doc = "Register `pwm_mc0_ch2_thre` reader"]
pub type R = crate::R<PwmMc0Ch2ThreSpec>;
#[doc = "Register `pwm_mc0_ch2_thre` writer"]
pub type W = crate::W<PwmMc0Ch2ThreSpec>;
#[doc = "Field `pwm_ch2_threl` reader - "]
pub type PwmCh2ThrelR = crate::FieldReader<u16>;
#[doc = "Field `pwm_ch2_threl` writer - "]
pub type PwmCh2ThrelW<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
#[doc = "Field `pwm_ch2_threh` reader - "]
pub type PwmCh2ThrehR = crate::FieldReader<u16>;
#[doc = "Field `pwm_ch2_threh` writer - "]
pub type PwmCh2ThrehW<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
impl R {
    #[doc = "Bits 0:15"]
    #[inline(always)]
    pub fn pwm_ch2_threl(&self) -> PwmCh2ThrelR {
        PwmCh2ThrelR::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31"]
    #[inline(always)]
    pub fn pwm_ch2_threh(&self) -> PwmCh2ThrehR {
        PwmCh2ThrehR::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15"]
    #[inline(always)]
    pub fn pwm_ch2_threl(&mut self) -> PwmCh2ThrelW<'_, PwmMc0Ch2ThreSpec> {
        PwmCh2ThrelW::new(self, 0)
    }
    #[doc = "Bits 16:31"]
    #[inline(always)]
    pub fn pwm_ch2_threh(&mut self) -> PwmCh2ThrehW<'_, PwmMc0Ch2ThreSpec> {
        PwmCh2ThrehW::new(self, 16)
    }
}
#[doc = "pwm_mc0_ch2_thre (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`pwm_mc0_ch2_thre::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwm_mc0_ch2_thre::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PwmMc0Ch2ThreSpec;
impl crate::RegisterSpec for PwmMc0Ch2ThreSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pwm_mc0_ch2_thre::R`](R) reader structure"]
impl crate::Readable for PwmMc0Ch2ThreSpec {}
#[doc = "`write(|w| ..)` method takes [`pwm_mc0_ch2_thre::W`](W) writer structure"]
impl crate::Writable for PwmMc0Ch2ThreSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets pwm_mc0_ch2_thre to value 0"]
impl crate::Resettable for PwmMc0Ch2ThreSpec {}
