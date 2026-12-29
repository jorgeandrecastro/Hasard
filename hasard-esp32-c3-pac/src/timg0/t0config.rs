#[doc = "Register `T0CONFIG` reader"]
pub type R = crate::R<T0configSpec>;
#[doc = "Register `T0CONFIG` writer"]
pub type W = crate::W<T0configSpec>;
#[doc = "Field `USE_XTAL` reader - reg_t0_use_xtal."]
pub type UseXtalR = crate::BitReader;
#[doc = "Field `USE_XTAL` writer - reg_t0_use_xtal."]
pub type UseXtalW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ALARM_EN` reader - reg_t0_alarm_en."]
pub type AlarmEnR = crate::BitReader;
#[doc = "Field `ALARM_EN` writer - reg_t0_alarm_en."]
pub type AlarmEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `DIVCNT_RST` writer - reg_t0_divcnt_rst."]
pub type DivcntRstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `DIVIDER` reader - reg_t0_divider."]
pub type DividerR = crate::FieldReader<u16>;
#[doc = "Field `DIVIDER` writer - reg_t0_divider."]
pub type DividerW<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
#[doc = "Field `AUTORELOAD` reader - reg_t0_autoreload."]
pub type AutoreloadR = crate::BitReader;
#[doc = "Field `AUTORELOAD` writer - reg_t0_autoreload."]
pub type AutoreloadW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `INCREASE` reader - reg_t0_increase."]
pub type IncreaseR = crate::BitReader;
#[doc = "Field `INCREASE` writer - reg_t0_increase."]
pub type IncreaseW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `EN` reader - reg_t0_en."]
pub type EnR = crate::BitReader;
#[doc = "Field `EN` writer - reg_t0_en."]
pub type EnW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 9 - reg_t0_use_xtal."]
    #[inline(always)]
    pub fn use_xtal(&self) -> UseXtalR {
        UseXtalR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - reg_t0_alarm_en."]
    #[inline(always)]
    pub fn alarm_en(&self) -> AlarmEnR {
        AlarmEnR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bits 13:28 - reg_t0_divider."]
    #[inline(always)]
    pub fn divider(&self) -> DividerR {
        DividerR::new(((self.bits >> 13) & 0xffff) as u16)
    }
    #[doc = "Bit 29 - reg_t0_autoreload."]
    #[inline(always)]
    pub fn autoreload(&self) -> AutoreloadR {
        AutoreloadR::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - reg_t0_increase."]
    #[inline(always)]
    pub fn increase(&self) -> IncreaseR {
        IncreaseR::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - reg_t0_en."]
    #[inline(always)]
    pub fn en(&self) -> EnR {
        EnR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 9 - reg_t0_use_xtal."]
    #[inline(always)]
    pub fn use_xtal(&mut self) -> UseXtalW<'_, T0configSpec> {
        UseXtalW::new(self, 9)
    }
    #[doc = "Bit 10 - reg_t0_alarm_en."]
    #[inline(always)]
    pub fn alarm_en(&mut self) -> AlarmEnW<'_, T0configSpec> {
        AlarmEnW::new(self, 10)
    }
    #[doc = "Bit 12 - reg_t0_divcnt_rst."]
    #[inline(always)]
    pub fn divcnt_rst(&mut self) -> DivcntRstW<'_, T0configSpec> {
        DivcntRstW::new(self, 12)
    }
    #[doc = "Bits 13:28 - reg_t0_divider."]
    #[inline(always)]
    pub fn divider(&mut self) -> DividerW<'_, T0configSpec> {
        DividerW::new(self, 13)
    }
    #[doc = "Bit 29 - reg_t0_autoreload."]
    #[inline(always)]
    pub fn autoreload(&mut self) -> AutoreloadW<'_, T0configSpec> {
        AutoreloadW::new(self, 29)
    }
    #[doc = "Bit 30 - reg_t0_increase."]
    #[inline(always)]
    pub fn increase(&mut self) -> IncreaseW<'_, T0configSpec> {
        IncreaseW::new(self, 30)
    }
    #[doc = "Bit 31 - reg_t0_en."]
    #[inline(always)]
    pub fn en(&mut self) -> EnW<'_, T0configSpec> {
        EnW::new(self, 31)
    }
}
#[doc = "TIMG_T0CONFIG_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`t0config::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`t0config::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct T0configSpec;
impl crate::RegisterSpec for T0configSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`t0config::R`](R) reader structure"]
impl crate::Readable for T0configSpec {}
#[doc = "`write(|w| ..)` method takes [`t0config::W`](W) writer structure"]
impl crate::Writable for T0configSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets T0CONFIG to value 0x6000_2000"]
impl crate::Resettable for T0configSpec {
    const RESET_VALUE: u32 = 0x6000_2000;
}
