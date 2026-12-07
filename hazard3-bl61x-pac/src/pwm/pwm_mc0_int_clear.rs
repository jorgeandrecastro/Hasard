#[doc = "Register `pwm_mc0_int_clear` reader"]
pub type R = crate::R<PwmMc0IntClearSpec>;
#[doc = "Register `pwm_mc0_int_clear` writer"]
pub type W = crate::W<PwmMc0IntClearSpec>;
#[doc = "Field `pwm_cr_pwm_ch0l_clr` reader - "]
pub type PwmCrPwmCh0lClrR = crate::BitReader;
#[doc = "Field `pwm_cr_pwm_ch0l_clr` writer - "]
pub type PwmCrPwmCh0lClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pwm_cr_pwm_ch0h_clr` reader - "]
pub type PwmCrPwmCh0hClrR = crate::BitReader;
#[doc = "Field `pwm_cr_pwm_ch0h_clr` writer - "]
pub type PwmCrPwmCh0hClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pwm_cr_pwm_ch1l_clr` reader - "]
pub type PwmCrPwmCh1lClrR = crate::BitReader;
#[doc = "Field `pwm_cr_pwm_ch1l_clr` writer - "]
pub type PwmCrPwmCh1lClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pwm_cr_pwm_ch1h_clr` reader - "]
pub type PwmCrPwmCh1hClrR = crate::BitReader;
#[doc = "Field `pwm_cr_pwm_ch1h_clr` writer - "]
pub type PwmCrPwmCh1hClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pwm_cr_pwm_ch2l_clr` reader - "]
pub type PwmCrPwmCh2lClrR = crate::BitReader;
#[doc = "Field `pwm_cr_pwm_ch2l_clr` writer - "]
pub type PwmCrPwmCh2lClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pwm_cr_pwm_ch2h_clr` reader - "]
pub type PwmCrPwmCh2hClrR = crate::BitReader;
#[doc = "Field `pwm_cr_pwm_ch2h_clr` writer - "]
pub type PwmCrPwmCh2hClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pwm_cr_pwm_ch3l_clr` reader - "]
pub type PwmCrPwmCh3lClrR = crate::BitReader;
#[doc = "Field `pwm_cr_pwm_ch3l_clr` writer - "]
pub type PwmCrPwmCh3lClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pwm_cr_pwm_ch3h_clr` reader - "]
pub type PwmCrPwmCh3hClrR = crate::BitReader;
#[doc = "Field `pwm_cr_pwm_ch3h_clr` writer - "]
pub type PwmCrPwmCh3hClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pwm_cr_pwm_prde_clr` reader - "]
pub type PwmCrPwmPrdeClrR = crate::BitReader;
#[doc = "Field `pwm_cr_pwm_prde_clr` writer - "]
pub type PwmCrPwmPrdeClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pwm_cr_pwm_brk_clr` reader - "]
pub type PwmCrPwmBrkClrR = crate::BitReader;
#[doc = "Field `pwm_cr_pwm_brk_clr` writer - "]
pub type PwmCrPwmBrkClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pwm_cr_pwm_rept_clr` reader - "]
pub type PwmCrPwmReptClrR = crate::BitReader;
#[doc = "Field `pwm_cr_pwm_rept_clr` writer - "]
pub type PwmCrPwmReptClrW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn pwm_cr_pwm_ch0l_clr(&self) -> PwmCrPwmCh0lClrR {
        PwmCrPwmCh0lClrR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn pwm_cr_pwm_ch0h_clr(&self) -> PwmCrPwmCh0hClrR {
        PwmCrPwmCh0hClrR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn pwm_cr_pwm_ch1l_clr(&self) -> PwmCrPwmCh1lClrR {
        PwmCrPwmCh1lClrR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn pwm_cr_pwm_ch1h_clr(&self) -> PwmCrPwmCh1hClrR {
        PwmCrPwmCh1hClrR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn pwm_cr_pwm_ch2l_clr(&self) -> PwmCrPwmCh2lClrR {
        PwmCrPwmCh2lClrR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn pwm_cr_pwm_ch2h_clr(&self) -> PwmCrPwmCh2hClrR {
        PwmCrPwmCh2hClrR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn pwm_cr_pwm_ch3l_clr(&self) -> PwmCrPwmCh3lClrR {
        PwmCrPwmCh3lClrR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn pwm_cr_pwm_ch3h_clr(&self) -> PwmCrPwmCh3hClrR {
        PwmCrPwmCh3hClrR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn pwm_cr_pwm_prde_clr(&self) -> PwmCrPwmPrdeClrR {
        PwmCrPwmPrdeClrR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn pwm_cr_pwm_brk_clr(&self) -> PwmCrPwmBrkClrR {
        PwmCrPwmBrkClrR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn pwm_cr_pwm_rept_clr(&self) -> PwmCrPwmReptClrR {
        PwmCrPwmReptClrR::new(((self.bits >> 10) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn pwm_cr_pwm_ch0l_clr(&mut self) -> PwmCrPwmCh0lClrW<'_, PwmMc0IntClearSpec> {
        PwmCrPwmCh0lClrW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn pwm_cr_pwm_ch0h_clr(&mut self) -> PwmCrPwmCh0hClrW<'_, PwmMc0IntClearSpec> {
        PwmCrPwmCh0hClrW::new(self, 1)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn pwm_cr_pwm_ch1l_clr(&mut self) -> PwmCrPwmCh1lClrW<'_, PwmMc0IntClearSpec> {
        PwmCrPwmCh1lClrW::new(self, 2)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn pwm_cr_pwm_ch1h_clr(&mut self) -> PwmCrPwmCh1hClrW<'_, PwmMc0IntClearSpec> {
        PwmCrPwmCh1hClrW::new(self, 3)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn pwm_cr_pwm_ch2l_clr(&mut self) -> PwmCrPwmCh2lClrW<'_, PwmMc0IntClearSpec> {
        PwmCrPwmCh2lClrW::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn pwm_cr_pwm_ch2h_clr(&mut self) -> PwmCrPwmCh2hClrW<'_, PwmMc0IntClearSpec> {
        PwmCrPwmCh2hClrW::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn pwm_cr_pwm_ch3l_clr(&mut self) -> PwmCrPwmCh3lClrW<'_, PwmMc0IntClearSpec> {
        PwmCrPwmCh3lClrW::new(self, 6)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn pwm_cr_pwm_ch3h_clr(&mut self) -> PwmCrPwmCh3hClrW<'_, PwmMc0IntClearSpec> {
        PwmCrPwmCh3hClrW::new(self, 7)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn pwm_cr_pwm_prde_clr(&mut self) -> PwmCrPwmPrdeClrW<'_, PwmMc0IntClearSpec> {
        PwmCrPwmPrdeClrW::new(self, 8)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn pwm_cr_pwm_brk_clr(&mut self) -> PwmCrPwmBrkClrW<'_, PwmMc0IntClearSpec> {
        PwmCrPwmBrkClrW::new(self, 9)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn pwm_cr_pwm_rept_clr(&mut self) -> PwmCrPwmReptClrW<'_, PwmMc0IntClearSpec> {
        PwmCrPwmReptClrW::new(self, 10)
    }
}
#[doc = "pwm_mc0_int_clear (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`pwm_mc0_int_clear::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwm_mc0_int_clear::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PwmMc0IntClearSpec;
impl crate::RegisterSpec for PwmMc0IntClearSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pwm_mc0_int_clear::R`](R) reader structure"]
impl crate::Readable for PwmMc0IntClearSpec {}
#[doc = "`write(|w| ..)` method takes [`pwm_mc0_int_clear::W`](W) writer structure"]
impl crate::Writable for PwmMc0IntClearSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets pwm_mc0_int_clear to value 0"]
impl crate::Resettable for PwmMc0IntClearSpec {}
