#[doc = "Register `analog_ctrl1` reader"]
pub type R = crate::R<AnalogCtrl1Spec>;
#[doc = "Register `analog_ctrl1` writer"]
pub type W = crate::W<AnalogCtrl1Spec>;
#[doc = "Field `rosc_calib_auto` reader - "]
pub type RoscCalibAutoR = crate::BitReader;
#[doc = "Field `rosc_calib_auto` writer - "]
pub type RoscCalibAutoW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `rosc_modify_auto` reader - "]
pub type RoscModifyAutoR = crate::BitReader;
#[doc = "Field `rosc_modify_auto` writer - "]
pub type RoscModifyAutoW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `dco_msw` reader - "]
pub type DcoMswR = crate::FieldReader<u16>;
#[doc = "Field `dco_msw` writer - "]
pub type DcoMswW<'a, REG> = crate::FieldWriter<'a, REG, 9, u16>;
#[doc = "Field `dco_ictrl` reader - "]
pub type DcoIctrlR = crate::FieldReader;
#[doc = "Field `dco_ictrl` writer - "]
pub type DcoIctrlW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `dco_trig_bit` reader - "]
pub type DcoTrigBitR = crate::BitReader;
#[doc = "Field `dco_trig_bit` writer - "]
pub type DcoTrigBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `dco_cnti` reader - "]
pub type DcoCntiR = crate::FieldReader<u16>;
#[doc = "Field `dco_cnti` writer - "]
pub type DcoCntiW<'a, REG> = crate::FieldWriter<'a, REG, 9, u16>;
#[doc = "Field `spi_rst_bit` reader - "]
pub type SpiRstBitR = crate::BitReader;
#[doc = "Field `spi_rst_bit` writer - "]
pub type SpiRstBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `dco_amsel_bit` reader - "]
pub type DcoAmselBitR = crate::BitReader;
#[doc = "Field `dco_amsel_bit` writer - "]
pub type DcoAmselBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `dco_div` reader - "]
pub type DcoDivR = crate::FieldReader;
#[doc = "Field `dco_div` writer - "]
pub type DcoDivW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `dco_tsten_bit` reader - "]
pub type DcoTstenBitR = crate::BitReader;
#[doc = "Field `dco_tsten_bit` writer - "]
pub type DcoTstenBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `rosc_tsten_bit` reader - "]
pub type RoscTstenBitR = crate::BitReader;
#[doc = "Field `rosc_tsten_bit` writer - "]
pub type RoscTstenBitW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn rosc_calib_auto(&self) -> RoscCalibAutoR {
        RoscCalibAutoR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn rosc_modify_auto(&self) -> RoscModifyAutoR {
        RoscModifyAutoR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:10"]
    #[inline(always)]
    pub fn dco_msw(&self) -> DcoMswR {
        DcoMswR::new(((self.bits >> 2) & 0x01ff) as u16)
    }
    #[doc = "Bits 11:13"]
    #[inline(always)]
    pub fn dco_ictrl(&self) -> DcoIctrlR {
        DcoIctrlR::new(((self.bits >> 11) & 7) as u8)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn dco_trig_bit(&self) -> DcoTrigBitR {
        DcoTrigBitR::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bits 16:24"]
    #[inline(always)]
    pub fn dco_cnti(&self) -> DcoCntiR {
        DcoCntiR::new(((self.bits >> 16) & 0x01ff) as u16)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn spi_rst_bit(&self) -> SpiRstBitR {
        SpiRstBitR::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn dco_amsel_bit(&self) -> DcoAmselBitR {
        DcoAmselBitR::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bits 27:29"]
    #[inline(always)]
    pub fn dco_div(&self) -> DcoDivR {
        DcoDivR::new(((self.bits >> 27) & 7) as u8)
    }
    #[doc = "Bit 30"]
    #[inline(always)]
    pub fn dco_tsten_bit(&self) -> DcoTstenBitR {
        DcoTstenBitR::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn rosc_tsten_bit(&self) -> RoscTstenBitR {
        RoscTstenBitR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn rosc_calib_auto(&mut self) -> RoscCalibAutoW<'_, AnalogCtrl1Spec> {
        RoscCalibAutoW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn rosc_modify_auto(&mut self) -> RoscModifyAutoW<'_, AnalogCtrl1Spec> {
        RoscModifyAutoW::new(self, 1)
    }
    #[doc = "Bits 2:10"]
    #[inline(always)]
    pub fn dco_msw(&mut self) -> DcoMswW<'_, AnalogCtrl1Spec> {
        DcoMswW::new(self, 2)
    }
    #[doc = "Bits 11:13"]
    #[inline(always)]
    pub fn dco_ictrl(&mut self) -> DcoIctrlW<'_, AnalogCtrl1Spec> {
        DcoIctrlW::new(self, 11)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn dco_trig_bit(&mut self) -> DcoTrigBitW<'_, AnalogCtrl1Spec> {
        DcoTrigBitW::new(self, 15)
    }
    #[doc = "Bits 16:24"]
    #[inline(always)]
    pub fn dco_cnti(&mut self) -> DcoCntiW<'_, AnalogCtrl1Spec> {
        DcoCntiW::new(self, 16)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn spi_rst_bit(&mut self) -> SpiRstBitW<'_, AnalogCtrl1Spec> {
        SpiRstBitW::new(self, 25)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn dco_amsel_bit(&mut self) -> DcoAmselBitW<'_, AnalogCtrl1Spec> {
        DcoAmselBitW::new(self, 26)
    }
    #[doc = "Bits 27:29"]
    #[inline(always)]
    pub fn dco_div(&mut self) -> DcoDivW<'_, AnalogCtrl1Spec> {
        DcoDivW::new(self, 27)
    }
    #[doc = "Bit 30"]
    #[inline(always)]
    pub fn dco_tsten_bit(&mut self) -> DcoTstenBitW<'_, AnalogCtrl1Spec> {
        DcoTstenBitW::new(self, 30)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn rosc_tsten_bit(&mut self) -> RoscTstenBitW<'_, AnalogCtrl1Spec> {
        RoscTstenBitW::new(self, 31)
    }
}
#[doc = "analog_ctrl1 register\n\nYou can [`read`](crate::Reg::read) this register and get [`analog_ctrl1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`analog_ctrl1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct AnalogCtrl1Spec;
impl crate::RegisterSpec for AnalogCtrl1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`analog_ctrl1::R`](R) reader structure"]
impl crate::Readable for AnalogCtrl1Spec {}
#[doc = "`write(|w| ..)` method takes [`analog_ctrl1::W`](W) writer structure"]
impl crate::Writable for AnalogCtrl1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets analog_ctrl1 to value 0"]
impl crate::Resettable for AnalogCtrl1Spec {}
