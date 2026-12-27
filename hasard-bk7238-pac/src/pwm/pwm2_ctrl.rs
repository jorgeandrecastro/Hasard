#[doc = "Register `pwm2_ctrl` reader"]
pub type R = crate::R<Pwm2CtrlSpec>;
#[doc = "Register `pwm2_ctrl` writer"]
pub type W = crate::W<Pwm2CtrlSpec>;
#[doc = "Field `mode0` reader - "]
pub type Mode0R = crate::FieldReader;
#[doc = "Field `mode0` writer - "]
pub type Mode0W<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `pwm_enable0` reader - "]
pub type PwmEnable0R = crate::BitReader;
#[doc = "Field `pwm_enable0` writer - "]
pub type PwmEnable0W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pwm_int_enable0` reader - "]
pub type PwmIntEnable0R = crate::BitReader;
#[doc = "Field `pwm_int_enable0` writer - "]
pub type PwmIntEnable0W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pwm_stop0` reader - "]
pub type PwmStop0R = crate::BitReader;
#[doc = "Field `pwm_stop0` writer - "]
pub type PwmStop0W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pwm_int_level0` reader - "]
pub type PwmIntLevel0R = crate::BitReader;
#[doc = "Field `pwm_int_level0` writer - "]
pub type PwmIntLevel0W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pwm_cfg_updata0` reader - "]
pub type PwmCfgUpdata0R = crate::BitReader;
#[doc = "Field `pwm_cfg_updata0` writer - "]
pub type PwmCfgUpdata0W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `mode1` reader - "]
pub type Mode1R = crate::FieldReader;
#[doc = "Field `mode1` writer - "]
pub type Mode1W<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `pwm_enable1` reader - "]
pub type PwmEnable1R = crate::BitReader;
#[doc = "Field `pwm_enable1` writer - "]
pub type PwmEnable1W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pwm_int_enable1` reader - "]
pub type PwmIntEnable1R = crate::BitReader;
#[doc = "Field `pwm_int_enable1` writer - "]
pub type PwmIntEnable1W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pwm_stop1` reader - "]
pub type PwmStop1R = crate::BitReader;
#[doc = "Field `pwm_stop1` writer - "]
pub type PwmStop1W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pwm_int_level1` reader - "]
pub type PwmIntLevel1R = crate::BitReader;
#[doc = "Field `pwm_int_level1` writer - "]
pub type PwmIntLevel1W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pwm_cfg_updata1` reader - "]
pub type PwmCfgUpdata1R = crate::BitReader;
#[doc = "Field `pwm_cfg_updata1` writer - "]
pub type PwmCfgUpdata1W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pwm_pre_div` reader - "]
pub type PwmPreDivR = crate::FieldReader;
#[doc = "Field `pwm_pre_div` writer - "]
pub type PwmPreDivW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `pwm_group_mode` reader - "]
pub type PwmGroupModeR = crate::BitReader;
#[doc = "Field `pwm_group_mode` writer - "]
pub type PwmGroupModeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pwm_group_mode_enable` reader - "]
pub type PwmGroupModeEnableR = crate::BitReader;
#[doc = "Field `pwm_group_mode_enable` writer - "]
pub type PwmGroupModeEnableW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pwm_int_stat0` reader - "]
pub type PwmIntStat0R = crate::BitReader;
#[doc = "Field `pwm_int_stat0` writer - "]
pub type PwmIntStat0W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pwm_int_stat1` reader - "]
pub type PwmIntStat1R = crate::BitReader;
#[doc = "Field `pwm_int_stat1` writer - "]
pub type PwmIntStat1W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:2"]
    #[inline(always)]
    pub fn mode0(&self) -> Mode0R {
        Mode0R::new((self.bits & 7) as u8)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn pwm_enable0(&self) -> PwmEnable0R {
        PwmEnable0R::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn pwm_int_enable0(&self) -> PwmIntEnable0R {
        PwmIntEnable0R::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn pwm_stop0(&self) -> PwmStop0R {
        PwmStop0R::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn pwm_int_level0(&self) -> PwmIntLevel0R {
        PwmIntLevel0R::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn pwm_cfg_updata0(&self) -> PwmCfgUpdata0R {
        PwmCfgUpdata0R::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bits 8:10"]
    #[inline(always)]
    pub fn mode1(&self) -> Mode1R {
        Mode1R::new(((self.bits >> 8) & 7) as u8)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn pwm_enable1(&self) -> PwmEnable1R {
        PwmEnable1R::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn pwm_int_enable1(&self) -> PwmIntEnable1R {
        PwmIntEnable1R::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn pwm_stop1(&self) -> PwmStop1R {
        PwmStop1R::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14"]
    #[inline(always)]
    pub fn pwm_int_level1(&self) -> PwmIntLevel1R {
        PwmIntLevel1R::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn pwm_cfg_updata1(&self) -> PwmCfgUpdata1R {
        PwmCfgUpdata1R::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bits 16:23"]
    #[inline(always)]
    pub fn pwm_pre_div(&self) -> PwmPreDivR {
        PwmPreDivR::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn pwm_group_mode(&self) -> PwmGroupModeR {
        PwmGroupModeR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn pwm_group_mode_enable(&self) -> PwmGroupModeEnableR {
        PwmGroupModeEnableR::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 30"]
    #[inline(always)]
    pub fn pwm_int_stat0(&self) -> PwmIntStat0R {
        PwmIntStat0R::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn pwm_int_stat1(&self) -> PwmIntStat1R {
        PwmIntStat1R::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:2"]
    #[inline(always)]
    pub fn mode0(&mut self) -> Mode0W<'_, Pwm2CtrlSpec> {
        Mode0W::new(self, 0)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn pwm_enable0(&mut self) -> PwmEnable0W<'_, Pwm2CtrlSpec> {
        PwmEnable0W::new(self, 3)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn pwm_int_enable0(&mut self) -> PwmIntEnable0W<'_, Pwm2CtrlSpec> {
        PwmIntEnable0W::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn pwm_stop0(&mut self) -> PwmStop0W<'_, Pwm2CtrlSpec> {
        PwmStop0W::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn pwm_int_level0(&mut self) -> PwmIntLevel0W<'_, Pwm2CtrlSpec> {
        PwmIntLevel0W::new(self, 6)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn pwm_cfg_updata0(&mut self) -> PwmCfgUpdata0W<'_, Pwm2CtrlSpec> {
        PwmCfgUpdata0W::new(self, 7)
    }
    #[doc = "Bits 8:10"]
    #[inline(always)]
    pub fn mode1(&mut self) -> Mode1W<'_, Pwm2CtrlSpec> {
        Mode1W::new(self, 8)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn pwm_enable1(&mut self) -> PwmEnable1W<'_, Pwm2CtrlSpec> {
        PwmEnable1W::new(self, 11)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn pwm_int_enable1(&mut self) -> PwmIntEnable1W<'_, Pwm2CtrlSpec> {
        PwmIntEnable1W::new(self, 12)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn pwm_stop1(&mut self) -> PwmStop1W<'_, Pwm2CtrlSpec> {
        PwmStop1W::new(self, 13)
    }
    #[doc = "Bit 14"]
    #[inline(always)]
    pub fn pwm_int_level1(&mut self) -> PwmIntLevel1W<'_, Pwm2CtrlSpec> {
        PwmIntLevel1W::new(self, 14)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn pwm_cfg_updata1(&mut self) -> PwmCfgUpdata1W<'_, Pwm2CtrlSpec> {
        PwmCfgUpdata1W::new(self, 15)
    }
    #[doc = "Bits 16:23"]
    #[inline(always)]
    pub fn pwm_pre_div(&mut self) -> PwmPreDivW<'_, Pwm2CtrlSpec> {
        PwmPreDivW::new(self, 16)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn pwm_group_mode(&mut self) -> PwmGroupModeW<'_, Pwm2CtrlSpec> {
        PwmGroupModeW::new(self, 24)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn pwm_group_mode_enable(&mut self) -> PwmGroupModeEnableW<'_, Pwm2CtrlSpec> {
        PwmGroupModeEnableW::new(self, 25)
    }
    #[doc = "Bit 30"]
    #[inline(always)]
    pub fn pwm_int_stat0(&mut self) -> PwmIntStat0W<'_, Pwm2CtrlSpec> {
        PwmIntStat0W::new(self, 30)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn pwm_int_stat1(&mut self) -> PwmIntStat1W<'_, Pwm2CtrlSpec> {
        PwmIntStat1W::new(self, 31)
    }
}
#[doc = "pwm2_ctrl register\n\nYou can [`read`](crate::Reg::read) this register and get [`pwm2_ctrl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwm2_ctrl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Pwm2CtrlSpec;
impl crate::RegisterSpec for Pwm2CtrlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pwm2_ctrl::R`](R) reader structure"]
impl crate::Readable for Pwm2CtrlSpec {}
#[doc = "`write(|w| ..)` method takes [`pwm2_ctrl::W`](W) writer structure"]
impl crate::Writable for Pwm2CtrlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets pwm2_ctrl to value 0"]
impl crate::Resettable for Pwm2CtrlSpec {}
