#[doc = "Register `pwm_mc0_dead_time` reader"]
pub type R = crate::R<PwmMc0DeadTimeSpec>;
#[doc = "Register `pwm_mc0_dead_time` writer"]
pub type W = crate::W<PwmMc0DeadTimeSpec>;
#[doc = "Field `pwm_ch0_dtg` reader - "]
pub type PwmCh0DtgR = crate::FieldReader;
#[doc = "Field `pwm_ch0_dtg` writer - "]
pub type PwmCh0DtgW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `pwm_ch1_dtg` reader - "]
pub type PwmCh1DtgR = crate::FieldReader;
#[doc = "Field `pwm_ch1_dtg` writer - "]
pub type PwmCh1DtgW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `pwm_ch2_dtg` reader - "]
pub type PwmCh2DtgR = crate::FieldReader;
#[doc = "Field `pwm_ch2_dtg` writer - "]
pub type PwmCh2DtgW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `pwm_ch3_dtg` reader - "]
pub type PwmCh3DtgR = crate::FieldReader;
#[doc = "Field `pwm_ch3_dtg` writer - "]
pub type PwmCh3DtgW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
impl R {
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn pwm_ch0_dtg(&self) -> PwmCh0DtgR {
        PwmCh0DtgR::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15"]
    #[inline(always)]
    pub fn pwm_ch1_dtg(&self) -> PwmCh1DtgR {
        PwmCh1DtgR::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:23"]
    #[inline(always)]
    pub fn pwm_ch2_dtg(&self) -> PwmCh2DtgR {
        PwmCh2DtgR::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bits 24:31"]
    #[inline(always)]
    pub fn pwm_ch3_dtg(&self) -> PwmCh3DtgR {
        PwmCh3DtgR::new(((self.bits >> 24) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn pwm_ch0_dtg(&mut self) -> PwmCh0DtgW<'_, PwmMc0DeadTimeSpec> {
        PwmCh0DtgW::new(self, 0)
    }
    #[doc = "Bits 8:15"]
    #[inline(always)]
    pub fn pwm_ch1_dtg(&mut self) -> PwmCh1DtgW<'_, PwmMc0DeadTimeSpec> {
        PwmCh1DtgW::new(self, 8)
    }
    #[doc = "Bits 16:23"]
    #[inline(always)]
    pub fn pwm_ch2_dtg(&mut self) -> PwmCh2DtgW<'_, PwmMc0DeadTimeSpec> {
        PwmCh2DtgW::new(self, 16)
    }
    #[doc = "Bits 24:31"]
    #[inline(always)]
    pub fn pwm_ch3_dtg(&mut self) -> PwmCh3DtgW<'_, PwmMc0DeadTimeSpec> {
        PwmCh3DtgW::new(self, 24)
    }
}
#[doc = "pwm_mc0_dead_time (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`pwm_mc0_dead_time::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwm_mc0_dead_time::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PwmMc0DeadTimeSpec;
impl crate::RegisterSpec for PwmMc0DeadTimeSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pwm_mc0_dead_time::R`](R) reader structure"]
impl crate::Readable for PwmMc0DeadTimeSpec {}
#[doc = "`write(|w| ..)` method takes [`pwm_mc0_dead_time::W`](W) writer structure"]
impl crate::Writable for PwmMc0DeadTimeSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets pwm_mc0_dead_time to value 0"]
impl crate::Resettable for PwmMc0DeadTimeSpec {}
