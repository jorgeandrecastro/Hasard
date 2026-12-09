#[doc = "Register `pwm_mc0_int_sts` reader"]
pub type R = crate::R<PwmMc0IntStsSpec>;
#[doc = "Register `pwm_mc0_int_sts` writer"]
pub type W = crate::W<PwmMc0IntStsSpec>;
#[doc = "Field `pwm_ch0l_int` reader - "]
pub type PwmCh0lIntR = crate::BitReader;
#[doc = "Field `pwm_ch0l_int` writer - "]
pub type PwmCh0lIntW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pwm_ch0h_int` reader - "]
pub type PwmCh0hIntR = crate::BitReader;
#[doc = "Field `pwm_ch0h_int` writer - "]
pub type PwmCh0hIntW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pwm_ch1l_int` reader - "]
pub type PwmCh1lIntR = crate::BitReader;
#[doc = "Field `pwm_ch1l_int` writer - "]
pub type PwmCh1lIntW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pwm_ch1h_int` reader - "]
pub type PwmCh1hIntR = crate::BitReader;
#[doc = "Field `pwm_ch1h_int` writer - "]
pub type PwmCh1hIntW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pwm_ch2l_int` reader - "]
pub type PwmCh2lIntR = crate::BitReader;
#[doc = "Field `pwm_ch2l_int` writer - "]
pub type PwmCh2lIntW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pwm_ch2h_int` reader - "]
pub type PwmCh2hIntR = crate::BitReader;
#[doc = "Field `pwm_ch2h_int` writer - "]
pub type PwmCh2hIntW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pwm_ch3l_int` reader - "]
pub type PwmCh3lIntR = crate::BitReader;
#[doc = "Field `pwm_ch3l_int` writer - "]
pub type PwmCh3lIntW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pwm_ch3h_int` reader - "]
pub type PwmCh3hIntR = crate::BitReader;
#[doc = "Field `pwm_ch3h_int` writer - "]
pub type PwmCh3hIntW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pwm_prde_int` reader - "]
pub type PwmPrdeIntR = crate::BitReader;
#[doc = "Field `pwm_prde_int` writer - "]
pub type PwmPrdeIntW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pwm_brk_int` reader - "]
pub type PwmBrkIntR = crate::BitReader;
#[doc = "Field `pwm_brk_int` writer - "]
pub type PwmBrkIntW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pwm_rept_int` reader - "]
pub type PwmReptIntR = crate::BitReader;
#[doc = "Field `pwm_rept_int` writer - "]
pub type PwmReptIntW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn pwm_ch0l_int(&self) -> PwmCh0lIntR {
        PwmCh0lIntR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn pwm_ch0h_int(&self) -> PwmCh0hIntR {
        PwmCh0hIntR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn pwm_ch1l_int(&self) -> PwmCh1lIntR {
        PwmCh1lIntR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn pwm_ch1h_int(&self) -> PwmCh1hIntR {
        PwmCh1hIntR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn pwm_ch2l_int(&self) -> PwmCh2lIntR {
        PwmCh2lIntR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn pwm_ch2h_int(&self) -> PwmCh2hIntR {
        PwmCh2hIntR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn pwm_ch3l_int(&self) -> PwmCh3lIntR {
        PwmCh3lIntR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn pwm_ch3h_int(&self) -> PwmCh3hIntR {
        PwmCh3hIntR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn pwm_prde_int(&self) -> PwmPrdeIntR {
        PwmPrdeIntR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn pwm_brk_int(&self) -> PwmBrkIntR {
        PwmBrkIntR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn pwm_rept_int(&self) -> PwmReptIntR {
        PwmReptIntR::new(((self.bits >> 10) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn pwm_ch0l_int(&mut self) -> PwmCh0lIntW<'_, PwmMc0IntStsSpec> {
        PwmCh0lIntW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn pwm_ch0h_int(&mut self) -> PwmCh0hIntW<'_, PwmMc0IntStsSpec> {
        PwmCh0hIntW::new(self, 1)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn pwm_ch1l_int(&mut self) -> PwmCh1lIntW<'_, PwmMc0IntStsSpec> {
        PwmCh1lIntW::new(self, 2)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn pwm_ch1h_int(&mut self) -> PwmCh1hIntW<'_, PwmMc0IntStsSpec> {
        PwmCh1hIntW::new(self, 3)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn pwm_ch2l_int(&mut self) -> PwmCh2lIntW<'_, PwmMc0IntStsSpec> {
        PwmCh2lIntW::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn pwm_ch2h_int(&mut self) -> PwmCh2hIntW<'_, PwmMc0IntStsSpec> {
        PwmCh2hIntW::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn pwm_ch3l_int(&mut self) -> PwmCh3lIntW<'_, PwmMc0IntStsSpec> {
        PwmCh3lIntW::new(self, 6)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn pwm_ch3h_int(&mut self) -> PwmCh3hIntW<'_, PwmMc0IntStsSpec> {
        PwmCh3hIntW::new(self, 7)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn pwm_prde_int(&mut self) -> PwmPrdeIntW<'_, PwmMc0IntStsSpec> {
        PwmPrdeIntW::new(self, 8)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn pwm_brk_int(&mut self) -> PwmBrkIntW<'_, PwmMc0IntStsSpec> {
        PwmBrkIntW::new(self, 9)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn pwm_rept_int(&mut self) -> PwmReptIntW<'_, PwmMc0IntStsSpec> {
        PwmReptIntW::new(self, 10)
    }
}
#[doc = "pwm_mc0_int_sts (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`pwm_mc0_int_sts::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwm_mc0_int_sts::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PwmMc0IntStsSpec;
impl crate::RegisterSpec for PwmMc0IntStsSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pwm_mc0_int_sts::R`](R) reader structure"]
impl crate::Readable for PwmMc0IntStsSpec {}
#[doc = "`write(|w| ..)` method takes [`pwm_mc0_int_sts::W`](W) writer structure"]
impl crate::Writable for PwmMc0IntStsSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets pwm_mc0_int_sts to value 0"]
impl crate::Resettable for PwmMc0IntStsSpec {}
