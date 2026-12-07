#[doc = "Register `pwm_mc0_int_mask` reader"]
pub type R = crate::R<PwmMc0IntMaskSpec>;
#[doc = "Register `pwm_mc0_int_mask` writer"]
pub type W = crate::W<PwmMc0IntMaskSpec>;
#[doc = "Field `pwm_cr_pwm_ch0l_mask` reader - "]
pub type PwmCrPwmCh0lMaskR = crate::BitReader;
#[doc = "Field `pwm_cr_pwm_ch0l_mask` writer - "]
pub type PwmCrPwmCh0lMaskW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pwm_cr_pwm_ch0h_mask` reader - "]
pub type PwmCrPwmCh0hMaskR = crate::BitReader;
#[doc = "Field `pwm_cr_pwm_ch0h_mask` writer - "]
pub type PwmCrPwmCh0hMaskW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pwm_cr_pwm_ch1l_mask` reader - "]
pub type PwmCrPwmCh1lMaskR = crate::BitReader;
#[doc = "Field `pwm_cr_pwm_ch1l_mask` writer - "]
pub type PwmCrPwmCh1lMaskW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pwm_cr_pwm_ch1h_mask` reader - "]
pub type PwmCrPwmCh1hMaskR = crate::BitReader;
#[doc = "Field `pwm_cr_pwm_ch1h_mask` writer - "]
pub type PwmCrPwmCh1hMaskW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pwm_cr_pwm_ch2l_mask` reader - "]
pub type PwmCrPwmCh2lMaskR = crate::BitReader;
#[doc = "Field `pwm_cr_pwm_ch2l_mask` writer - "]
pub type PwmCrPwmCh2lMaskW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pwm_cr_pwm_ch2h_mask` reader - "]
pub type PwmCrPwmCh2hMaskR = crate::BitReader;
#[doc = "Field `pwm_cr_pwm_ch2h_mask` writer - "]
pub type PwmCrPwmCh2hMaskW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pwm_cr_pwm_ch3l_mask` reader - "]
pub type PwmCrPwmCh3lMaskR = crate::BitReader;
#[doc = "Field `pwm_cr_pwm_ch3l_mask` writer - "]
pub type PwmCrPwmCh3lMaskW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pwm_cr_pwm_ch3h_mask` reader - "]
pub type PwmCrPwmCh3hMaskR = crate::BitReader;
#[doc = "Field `pwm_cr_pwm_ch3h_mask` writer - "]
pub type PwmCrPwmCh3hMaskW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pwm_cr_pwm_prde_mask` reader - "]
pub type PwmCrPwmPrdeMaskR = crate::BitReader;
#[doc = "Field `pwm_cr_pwm_prde_mask` writer - "]
pub type PwmCrPwmPrdeMaskW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pwm_cr_pwm_brk_mask` reader - "]
pub type PwmCrPwmBrkMaskR = crate::BitReader;
#[doc = "Field `pwm_cr_pwm_brk_mask` writer - "]
pub type PwmCrPwmBrkMaskW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pwm_cr_pwm_rept_mask` reader - "]
pub type PwmCrPwmReptMaskR = crate::BitReader;
#[doc = "Field `pwm_cr_pwm_rept_mask` writer - "]
pub type PwmCrPwmReptMaskW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn pwm_cr_pwm_ch0l_mask(&self) -> PwmCrPwmCh0lMaskR {
        PwmCrPwmCh0lMaskR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn pwm_cr_pwm_ch0h_mask(&self) -> PwmCrPwmCh0hMaskR {
        PwmCrPwmCh0hMaskR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn pwm_cr_pwm_ch1l_mask(&self) -> PwmCrPwmCh1lMaskR {
        PwmCrPwmCh1lMaskR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn pwm_cr_pwm_ch1h_mask(&self) -> PwmCrPwmCh1hMaskR {
        PwmCrPwmCh1hMaskR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn pwm_cr_pwm_ch2l_mask(&self) -> PwmCrPwmCh2lMaskR {
        PwmCrPwmCh2lMaskR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn pwm_cr_pwm_ch2h_mask(&self) -> PwmCrPwmCh2hMaskR {
        PwmCrPwmCh2hMaskR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn pwm_cr_pwm_ch3l_mask(&self) -> PwmCrPwmCh3lMaskR {
        PwmCrPwmCh3lMaskR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn pwm_cr_pwm_ch3h_mask(&self) -> PwmCrPwmCh3hMaskR {
        PwmCrPwmCh3hMaskR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn pwm_cr_pwm_prde_mask(&self) -> PwmCrPwmPrdeMaskR {
        PwmCrPwmPrdeMaskR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn pwm_cr_pwm_brk_mask(&self) -> PwmCrPwmBrkMaskR {
        PwmCrPwmBrkMaskR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn pwm_cr_pwm_rept_mask(&self) -> PwmCrPwmReptMaskR {
        PwmCrPwmReptMaskR::new(((self.bits >> 10) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn pwm_cr_pwm_ch0l_mask(&mut self) -> PwmCrPwmCh0lMaskW<'_, PwmMc0IntMaskSpec> {
        PwmCrPwmCh0lMaskW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn pwm_cr_pwm_ch0h_mask(&mut self) -> PwmCrPwmCh0hMaskW<'_, PwmMc0IntMaskSpec> {
        PwmCrPwmCh0hMaskW::new(self, 1)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn pwm_cr_pwm_ch1l_mask(&mut self) -> PwmCrPwmCh1lMaskW<'_, PwmMc0IntMaskSpec> {
        PwmCrPwmCh1lMaskW::new(self, 2)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn pwm_cr_pwm_ch1h_mask(&mut self) -> PwmCrPwmCh1hMaskW<'_, PwmMc0IntMaskSpec> {
        PwmCrPwmCh1hMaskW::new(self, 3)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn pwm_cr_pwm_ch2l_mask(&mut self) -> PwmCrPwmCh2lMaskW<'_, PwmMc0IntMaskSpec> {
        PwmCrPwmCh2lMaskW::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn pwm_cr_pwm_ch2h_mask(&mut self) -> PwmCrPwmCh2hMaskW<'_, PwmMc0IntMaskSpec> {
        PwmCrPwmCh2hMaskW::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn pwm_cr_pwm_ch3l_mask(&mut self) -> PwmCrPwmCh3lMaskW<'_, PwmMc0IntMaskSpec> {
        PwmCrPwmCh3lMaskW::new(self, 6)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn pwm_cr_pwm_ch3h_mask(&mut self) -> PwmCrPwmCh3hMaskW<'_, PwmMc0IntMaskSpec> {
        PwmCrPwmCh3hMaskW::new(self, 7)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn pwm_cr_pwm_prde_mask(&mut self) -> PwmCrPwmPrdeMaskW<'_, PwmMc0IntMaskSpec> {
        PwmCrPwmPrdeMaskW::new(self, 8)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn pwm_cr_pwm_brk_mask(&mut self) -> PwmCrPwmBrkMaskW<'_, PwmMc0IntMaskSpec> {
        PwmCrPwmBrkMaskW::new(self, 9)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn pwm_cr_pwm_rept_mask(&mut self) -> PwmCrPwmReptMaskW<'_, PwmMc0IntMaskSpec> {
        PwmCrPwmReptMaskW::new(self, 10)
    }
}
#[doc = "pwm_mc0_int_mask (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`pwm_mc0_int_mask::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwm_mc0_int_mask::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PwmMc0IntMaskSpec;
impl crate::RegisterSpec for PwmMc0IntMaskSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pwm_mc0_int_mask::R`](R) reader structure"]
impl crate::Readable for PwmMc0IntMaskSpec {}
#[doc = "`write(|w| ..)` method takes [`pwm_mc0_int_mask::W`](W) writer structure"]
impl crate::Writable for PwmMc0IntMaskSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets pwm_mc0_int_mask to value 0"]
impl crate::Resettable for PwmMc0IntMaskSpec {}
