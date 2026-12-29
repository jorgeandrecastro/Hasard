#[doc = "Register `BROWN_OUT` reader"]
pub type R = crate::R<BrownOutSpec>;
#[doc = "Register `BROWN_OUT` writer"]
pub type W = crate::W<BrownOutSpec>;
#[doc = "Field `BROWN_OUT_INT_WAIT` reader - brown out interrupt wait cycles"]
pub type BrownOutIntWaitR = crate::FieldReader<u16>;
#[doc = "Field `BROWN_OUT_INT_WAIT` writer - brown out interrupt wait cycles"]
pub type BrownOutIntWaitW<'a, REG> = crate::FieldWriter<'a, REG, 10, u16>;
#[doc = "Field `BROWN_OUT_CLOSE_FLASH_ENA` reader - enable close flash when brown out happens"]
pub type BrownOutCloseFlashEnaR = crate::BitReader;
#[doc = "Field `BROWN_OUT_CLOSE_FLASH_ENA` writer - enable close flash when brown out happens"]
pub type BrownOutCloseFlashEnaW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `BROWN_OUT_PD_RF_ENA` reader - enable power down RF when brown out happens"]
pub type BrownOutPdRfEnaR = crate::BitReader;
#[doc = "Field `BROWN_OUT_PD_RF_ENA` writer - enable power down RF when brown out happens"]
pub type BrownOutPdRfEnaW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `BROWN_OUT_RST_WAIT` reader - brown out reset wait cycles"]
pub type BrownOutRstWaitR = crate::FieldReader<u16>;
#[doc = "Field `BROWN_OUT_RST_WAIT` writer - brown out reset wait cycles"]
pub type BrownOutRstWaitW<'a, REG> = crate::FieldWriter<'a, REG, 10, u16>;
#[doc = "Field `BROWN_OUT_RST_ENA` reader - enable brown out reset"]
pub type BrownOutRstEnaR = crate::BitReader;
#[doc = "Field `BROWN_OUT_RST_ENA` writer - enable brown out reset"]
pub type BrownOutRstEnaW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `BROWN_OUT_RST_SEL` reader - 1: 4-pos reset"]
pub type BrownOutRstSelR = crate::BitReader;
#[doc = "Field `BROWN_OUT_RST_SEL` writer - 1: 4-pos reset"]
pub type BrownOutRstSelW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `BROWN_OUT_ANA_RST_EN` reader - brown_out origin reset enable"]
pub type BrownOutAnaRstEnR = crate::BitReader;
#[doc = "Field `BROWN_OUT_ANA_RST_EN` writer - brown_out origin reset enable"]
pub type BrownOutAnaRstEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `BROWN_OUT_CNT_CLR` writer - clear brown out counter"]
pub type BrownOutCntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `BROWN_OUT_ENA` reader - enable brown out"]
pub type BrownOutEnaR = crate::BitReader;
#[doc = "Field `BROWN_OUT_ENA` writer - enable brown out"]
pub type BrownOutEnaW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `DET` reader - the flag of brown det from analog"]
pub type DetR = crate::BitReader;
impl R {
    #[doc = "Bits 4:13 - brown out interrupt wait cycles"]
    #[inline(always)]
    pub fn brown_out_int_wait(&self) -> BrownOutIntWaitR {
        BrownOutIntWaitR::new(((self.bits >> 4) & 0x03ff) as u16)
    }
    #[doc = "Bit 14 - enable close flash when brown out happens"]
    #[inline(always)]
    pub fn brown_out_close_flash_ena(&self) -> BrownOutCloseFlashEnaR {
        BrownOutCloseFlashEnaR::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - enable power down RF when brown out happens"]
    #[inline(always)]
    pub fn brown_out_pd_rf_ena(&self) -> BrownOutPdRfEnaR {
        BrownOutPdRfEnaR::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bits 16:25 - brown out reset wait cycles"]
    #[inline(always)]
    pub fn brown_out_rst_wait(&self) -> BrownOutRstWaitR {
        BrownOutRstWaitR::new(((self.bits >> 16) & 0x03ff) as u16)
    }
    #[doc = "Bit 26 - enable brown out reset"]
    #[inline(always)]
    pub fn brown_out_rst_ena(&self) -> BrownOutRstEnaR {
        BrownOutRstEnaR::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - 1: 4-pos reset"]
    #[inline(always)]
    pub fn brown_out_rst_sel(&self) -> BrownOutRstSelR {
        BrownOutRstSelR::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - brown_out origin reset enable"]
    #[inline(always)]
    pub fn brown_out_ana_rst_en(&self) -> BrownOutAnaRstEnR {
        BrownOutAnaRstEnR::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 30 - enable brown out"]
    #[inline(always)]
    pub fn brown_out_ena(&self) -> BrownOutEnaR {
        BrownOutEnaR::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - the flag of brown det from analog"]
    #[inline(always)]
    pub fn det(&self) -> DetR {
        DetR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 4:13 - brown out interrupt wait cycles"]
    #[inline(always)]
    pub fn brown_out_int_wait(&mut self) -> BrownOutIntWaitW<'_, BrownOutSpec> {
        BrownOutIntWaitW::new(self, 4)
    }
    #[doc = "Bit 14 - enable close flash when brown out happens"]
    #[inline(always)]
    pub fn brown_out_close_flash_ena(&mut self) -> BrownOutCloseFlashEnaW<'_, BrownOutSpec> {
        BrownOutCloseFlashEnaW::new(self, 14)
    }
    #[doc = "Bit 15 - enable power down RF when brown out happens"]
    #[inline(always)]
    pub fn brown_out_pd_rf_ena(&mut self) -> BrownOutPdRfEnaW<'_, BrownOutSpec> {
        BrownOutPdRfEnaW::new(self, 15)
    }
    #[doc = "Bits 16:25 - brown out reset wait cycles"]
    #[inline(always)]
    pub fn brown_out_rst_wait(&mut self) -> BrownOutRstWaitW<'_, BrownOutSpec> {
        BrownOutRstWaitW::new(self, 16)
    }
    #[doc = "Bit 26 - enable brown out reset"]
    #[inline(always)]
    pub fn brown_out_rst_ena(&mut self) -> BrownOutRstEnaW<'_, BrownOutSpec> {
        BrownOutRstEnaW::new(self, 26)
    }
    #[doc = "Bit 27 - 1: 4-pos reset"]
    #[inline(always)]
    pub fn brown_out_rst_sel(&mut self) -> BrownOutRstSelW<'_, BrownOutSpec> {
        BrownOutRstSelW::new(self, 27)
    }
    #[doc = "Bit 28 - brown_out origin reset enable"]
    #[inline(always)]
    pub fn brown_out_ana_rst_en(&mut self) -> BrownOutAnaRstEnW<'_, BrownOutSpec> {
        BrownOutAnaRstEnW::new(self, 28)
    }
    #[doc = "Bit 29 - clear brown out counter"]
    #[inline(always)]
    pub fn brown_out_cnt_clr(&mut self) -> BrownOutCntClrW<'_, BrownOutSpec> {
        BrownOutCntClrW::new(self, 29)
    }
    #[doc = "Bit 30 - enable brown out"]
    #[inline(always)]
    pub fn brown_out_ena(&mut self) -> BrownOutEnaW<'_, BrownOutSpec> {
        BrownOutEnaW::new(self, 30)
    }
}
#[doc = "rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`brown_out::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`brown_out::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct BrownOutSpec;
impl crate::RegisterSpec for BrownOutSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`brown_out::R`](R) reader structure"]
impl crate::Readable for BrownOutSpec {}
#[doc = "`write(|w| ..)` method takes [`brown_out::W`](W) writer structure"]
impl crate::Writable for BrownOutSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets BROWN_OUT to value 0x43ff_0010"]
impl crate::Resettable for BrownOutSpec {
    const RESET_VALUE: u32 = 0x43ff_0010;
}
