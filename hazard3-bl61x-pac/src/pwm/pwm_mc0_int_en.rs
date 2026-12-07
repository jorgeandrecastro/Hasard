#[doc = "Register `pwm_mc0_int_en` reader"]
pub type R = crate::R<PwmMc0IntEnSpec>;
#[doc = "Register `pwm_mc0_int_en` writer"]
pub type W = crate::W<PwmMc0IntEnSpec>;
#[doc = "Field `pwm_cr_pwm_ch0l_en` reader - "]
pub type PwmCrPwmCh0lEnR = crate::BitReader;
#[doc = "Field `pwm_cr_pwm_ch0l_en` writer - "]
pub type PwmCrPwmCh0lEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pwm_cr_pwm_ch0h_en` reader - "]
pub type PwmCrPwmCh0hEnR = crate::BitReader;
#[doc = "Field `pwm_cr_pwm_ch0h_en` writer - "]
pub type PwmCrPwmCh0hEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pwm_cr_pwm_ch1l_en` reader - "]
pub type PwmCrPwmCh1lEnR = crate::BitReader;
#[doc = "Field `pwm_cr_pwm_ch1l_en` writer - "]
pub type PwmCrPwmCh1lEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pwm_cr_pwm_ch1h_en` reader - "]
pub type PwmCrPwmCh1hEnR = crate::BitReader;
#[doc = "Field `pwm_cr_pwm_ch1h_en` writer - "]
pub type PwmCrPwmCh1hEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pwm_cr_pwm_ch2l_en` reader - "]
pub type PwmCrPwmCh2lEnR = crate::BitReader;
#[doc = "Field `pwm_cr_pwm_ch2l_en` writer - "]
pub type PwmCrPwmCh2lEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pwm_cr_pwm_ch2h_en` reader - "]
pub type PwmCrPwmCh2hEnR = crate::BitReader;
#[doc = "Field `pwm_cr_pwm_ch2h_en` writer - "]
pub type PwmCrPwmCh2hEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pwm_cr_pwm_ch3l_en` reader - "]
pub type PwmCrPwmCh3lEnR = crate::BitReader;
#[doc = "Field `pwm_cr_pwm_ch3l_en` writer - "]
pub type PwmCrPwmCh3lEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pwm_cr_pwm_ch3h_en` reader - "]
pub type PwmCrPwmCh3hEnR = crate::BitReader;
#[doc = "Field `pwm_cr_pwm_ch3h_en` writer - "]
pub type PwmCrPwmCh3hEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pwm_cr_pwm_prde_en` reader - "]
pub type PwmCrPwmPrdeEnR = crate::BitReader;
#[doc = "Field `pwm_cr_pwm_prde_en` writer - "]
pub type PwmCrPwmPrdeEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pwm_cr_pwm_brk_en` reader - "]
pub type PwmCrPwmBrkEnR = crate::BitReader;
#[doc = "Field `pwm_cr_pwm_brk_en` writer - "]
pub type PwmCrPwmBrkEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pwm_cr_pwm_rept_en` reader - "]
pub type PwmCrPwmReptEnR = crate::BitReader;
#[doc = "Field `pwm_cr_pwm_rept_en` writer - "]
pub type PwmCrPwmReptEnW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn pwm_cr_pwm_ch0l_en(&self) -> PwmCrPwmCh0lEnR {
        PwmCrPwmCh0lEnR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn pwm_cr_pwm_ch0h_en(&self) -> PwmCrPwmCh0hEnR {
        PwmCrPwmCh0hEnR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn pwm_cr_pwm_ch1l_en(&self) -> PwmCrPwmCh1lEnR {
        PwmCrPwmCh1lEnR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn pwm_cr_pwm_ch1h_en(&self) -> PwmCrPwmCh1hEnR {
        PwmCrPwmCh1hEnR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn pwm_cr_pwm_ch2l_en(&self) -> PwmCrPwmCh2lEnR {
        PwmCrPwmCh2lEnR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn pwm_cr_pwm_ch2h_en(&self) -> PwmCrPwmCh2hEnR {
        PwmCrPwmCh2hEnR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn pwm_cr_pwm_ch3l_en(&self) -> PwmCrPwmCh3lEnR {
        PwmCrPwmCh3lEnR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn pwm_cr_pwm_ch3h_en(&self) -> PwmCrPwmCh3hEnR {
        PwmCrPwmCh3hEnR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn pwm_cr_pwm_prde_en(&self) -> PwmCrPwmPrdeEnR {
        PwmCrPwmPrdeEnR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn pwm_cr_pwm_brk_en(&self) -> PwmCrPwmBrkEnR {
        PwmCrPwmBrkEnR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn pwm_cr_pwm_rept_en(&self) -> PwmCrPwmReptEnR {
        PwmCrPwmReptEnR::new(((self.bits >> 10) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn pwm_cr_pwm_ch0l_en(&mut self) -> PwmCrPwmCh0lEnW<'_, PwmMc0IntEnSpec> {
        PwmCrPwmCh0lEnW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn pwm_cr_pwm_ch0h_en(&mut self) -> PwmCrPwmCh0hEnW<'_, PwmMc0IntEnSpec> {
        PwmCrPwmCh0hEnW::new(self, 1)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn pwm_cr_pwm_ch1l_en(&mut self) -> PwmCrPwmCh1lEnW<'_, PwmMc0IntEnSpec> {
        PwmCrPwmCh1lEnW::new(self, 2)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn pwm_cr_pwm_ch1h_en(&mut self) -> PwmCrPwmCh1hEnW<'_, PwmMc0IntEnSpec> {
        PwmCrPwmCh1hEnW::new(self, 3)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn pwm_cr_pwm_ch2l_en(&mut self) -> PwmCrPwmCh2lEnW<'_, PwmMc0IntEnSpec> {
        PwmCrPwmCh2lEnW::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn pwm_cr_pwm_ch2h_en(&mut self) -> PwmCrPwmCh2hEnW<'_, PwmMc0IntEnSpec> {
        PwmCrPwmCh2hEnW::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn pwm_cr_pwm_ch3l_en(&mut self) -> PwmCrPwmCh3lEnW<'_, PwmMc0IntEnSpec> {
        PwmCrPwmCh3lEnW::new(self, 6)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn pwm_cr_pwm_ch3h_en(&mut self) -> PwmCrPwmCh3hEnW<'_, PwmMc0IntEnSpec> {
        PwmCrPwmCh3hEnW::new(self, 7)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn pwm_cr_pwm_prde_en(&mut self) -> PwmCrPwmPrdeEnW<'_, PwmMc0IntEnSpec> {
        PwmCrPwmPrdeEnW::new(self, 8)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn pwm_cr_pwm_brk_en(&mut self) -> PwmCrPwmBrkEnW<'_, PwmMc0IntEnSpec> {
        PwmCrPwmBrkEnW::new(self, 9)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn pwm_cr_pwm_rept_en(&mut self) -> PwmCrPwmReptEnW<'_, PwmMc0IntEnSpec> {
        PwmCrPwmReptEnW::new(self, 10)
    }
}
#[doc = "pwm_mc0_int_en (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`pwm_mc0_int_en::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwm_mc0_int_en::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PwmMc0IntEnSpec;
impl crate::RegisterSpec for PwmMc0IntEnSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pwm_mc0_int_en::R`](R) reader structure"]
impl crate::Readable for PwmMc0IntEnSpec {}
#[doc = "`write(|w| ..)` method takes [`pwm_mc0_int_en::W`](W) writer structure"]
impl crate::Writable for PwmMc0IntEnSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets pwm_mc0_int_en to value 0"]
impl crate::Resettable for PwmMc0IntEnSpec {}
