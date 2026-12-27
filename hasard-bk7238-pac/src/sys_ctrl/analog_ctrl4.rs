#[doc = "Register `analog_ctrl4` reader"]
pub type R = crate::R<AnalogCtrl4Spec>;
#[doc = "Register `analog_ctrl4` writer"]
pub type W = crate::W<AnalogCtrl4Spec>;
#[doc = "Field `analog_buf_sel_tx_bit` reader - "]
pub type AnalogBufSelTxBitR = crate::BitReader;
#[doc = "Field `analog_buf_sel_tx_bit` writer - "]
pub type AnalogBufSelTxBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `gadc_cal_sel` reader - "]
pub type GadcCalSelR = crate::FieldReader;
#[doc = "Field `gadc_cal_sel` writer - "]
pub type GadcCalSelW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `vref_sel_bit` reader - "]
pub type VrefSelBitR = crate::BitReader;
#[doc = "Field `vref_sel_bit` writer - "]
pub type VrefSelBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `bgcal_en_bit` reader - "]
pub type BgcalEnBitR = crate::BitReader;
#[doc = "Field `bgcal_en_bit` writer - "]
pub type BgcalEnBitW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn analog_buf_sel_tx_bit(&self) -> AnalogBufSelTxBitR {
        AnalogBufSelTxBitR::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 24:27"]
    #[inline(always)]
    pub fn gadc_cal_sel(&self) -> GadcCalSelR {
        GadcCalSelR::new(((self.bits >> 24) & 0x0f) as u8)
    }
    #[doc = "Bit 30"]
    #[inline(always)]
    pub fn vref_sel_bit(&self) -> VrefSelBitR {
        VrefSelBitR::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn bgcal_en_bit(&self) -> BgcalEnBitR {
        BgcalEnBitR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn analog_buf_sel_tx_bit(&mut self) -> AnalogBufSelTxBitW<'_, AnalogCtrl4Spec> {
        AnalogBufSelTxBitW::new(self, 0)
    }
    #[doc = "Bits 24:27"]
    #[inline(always)]
    pub fn gadc_cal_sel(&mut self) -> GadcCalSelW<'_, AnalogCtrl4Spec> {
        GadcCalSelW::new(self, 24)
    }
    #[doc = "Bit 30"]
    #[inline(always)]
    pub fn vref_sel_bit(&mut self) -> VrefSelBitW<'_, AnalogCtrl4Spec> {
        VrefSelBitW::new(self, 30)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn bgcal_en_bit(&mut self) -> BgcalEnBitW<'_, AnalogCtrl4Spec> {
        BgcalEnBitW::new(self, 31)
    }
}
#[doc = "analog_ctrl4 register\n\nYou can [`read`](crate::Reg::read) this register and get [`analog_ctrl4::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`analog_ctrl4::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct AnalogCtrl4Spec;
impl crate::RegisterSpec for AnalogCtrl4Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`analog_ctrl4::R`](R) reader structure"]
impl crate::Readable for AnalogCtrl4Spec {}
#[doc = "`write(|w| ..)` method takes [`analog_ctrl4::W`](W) writer structure"]
impl crate::Writable for AnalogCtrl4Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets analog_ctrl4 to value 0"]
impl crate::Resettable for AnalogCtrl4Spec {}
