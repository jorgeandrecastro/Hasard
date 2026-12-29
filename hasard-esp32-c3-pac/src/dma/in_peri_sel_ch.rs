#[doc = "Register `IN_PERI_SEL_CH%s` reader"]
pub type R = crate::R<InPeriSelChSpec>;
#[doc = "Register `IN_PERI_SEL_CH%s` writer"]
pub type W = crate::W<InPeriSelChSpec>;
#[doc = "Field `PERI_IN_SEL` reader - This register is used to select peripheral for Rx channel 0. 0:SPI2. 1: reserved. 2: UHCI0. 3: I2S0. 4: reserved. 5: reserved. 6: AES. 7: SHA. 8: ADC_DAC."]
pub type PeriInSelR = crate::FieldReader;
#[doc = "Field `PERI_IN_SEL` writer - This register is used to select peripheral for Rx channel 0. 0:SPI2. 1: reserved. 2: UHCI0. 3: I2S0. 4: reserved. 5: reserved. 6: AES. 7: SHA. 8: ADC_DAC."]
pub type PeriInSelW<'a, REG> = crate::FieldWriter<'a, REG, 6>;
impl R {
    #[doc = "Bits 0:5 - This register is used to select peripheral for Rx channel 0. 0:SPI2. 1: reserved. 2: UHCI0. 3: I2S0. 4: reserved. 5: reserved. 6: AES. 7: SHA. 8: ADC_DAC."]
    #[inline(always)]
    pub fn peri_in_sel(&self) -> PeriInSelR {
        PeriInSelR::new((self.bits & 0x3f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:5 - This register is used to select peripheral for Rx channel 0. 0:SPI2. 1: reserved. 2: UHCI0. 3: I2S0. 4: reserved. 5: reserved. 6: AES. 7: SHA. 8: ADC_DAC."]
    #[inline(always)]
    pub fn peri_in_sel(&mut self) -> PeriInSelW<'_, InPeriSelChSpec> {
        PeriInSelW::new(self, 0)
    }
}
#[doc = "DMA_IN_PERI_SEL_CH%s_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`in_peri_sel_ch::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`in_peri_sel_ch::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct InPeriSelChSpec;
impl crate::RegisterSpec for InPeriSelChSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`in_peri_sel_ch::R`](R) reader structure"]
impl crate::Readable for InPeriSelChSpec {}
#[doc = "`write(|w| ..)` method takes [`in_peri_sel_ch::W`](W) writer structure"]
impl crate::Writable for InPeriSelChSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets IN_PERI_SEL_CH%s to value 0x3f"]
impl crate::Resettable for InPeriSelChSpec {
    const RESET_VALUE: u32 = 0x3f;
}
