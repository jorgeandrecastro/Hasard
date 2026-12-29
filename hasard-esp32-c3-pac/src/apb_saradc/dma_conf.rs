#[doc = "Register `DMA_CONF` reader"]
pub type R = crate::R<DmaConfSpec>;
#[doc = "Register `DMA_CONF` writer"]
pub type W = crate::W<DmaConfSpec>;
#[doc = "Field `APB_ADC_EOF_NUM` reader - the dma_in_suc_eof gen when sample cnt = spi_eof_num"]
pub type ApbAdcEofNumR = crate::FieldReader<u16>;
#[doc = "Field `APB_ADC_EOF_NUM` writer - the dma_in_suc_eof gen when sample cnt = spi_eof_num"]
pub type ApbAdcEofNumW<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
#[doc = "Field `APB_ADC_RESET_FSM` reader - reset_apb_adc_state"]
pub type ApbAdcResetFsmR = crate::BitReader;
#[doc = "Field `APB_ADC_RESET_FSM` writer - reset_apb_adc_state"]
pub type ApbAdcResetFsmW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `APB_ADC_TRANS` reader - enable apb_adc use spi_dma"]
pub type ApbAdcTransR = crate::BitReader;
#[doc = "Field `APB_ADC_TRANS` writer - enable apb_adc use spi_dma"]
pub type ApbAdcTransW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:15 - the dma_in_suc_eof gen when sample cnt = spi_eof_num"]
    #[inline(always)]
    pub fn apb_adc_eof_num(&self) -> ApbAdcEofNumR {
        ApbAdcEofNumR::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bit 30 - reset_apb_adc_state"]
    #[inline(always)]
    pub fn apb_adc_reset_fsm(&self) -> ApbAdcResetFsmR {
        ApbAdcResetFsmR::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - enable apb_adc use spi_dma"]
    #[inline(always)]
    pub fn apb_adc_trans(&self) -> ApbAdcTransR {
        ApbAdcTransR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:15 - the dma_in_suc_eof gen when sample cnt = spi_eof_num"]
    #[inline(always)]
    pub fn apb_adc_eof_num(&mut self) -> ApbAdcEofNumW<'_, DmaConfSpec> {
        ApbAdcEofNumW::new(self, 0)
    }
    #[doc = "Bit 30 - reset_apb_adc_state"]
    #[inline(always)]
    pub fn apb_adc_reset_fsm(&mut self) -> ApbAdcResetFsmW<'_, DmaConfSpec> {
        ApbAdcResetFsmW::new(self, 30)
    }
    #[doc = "Bit 31 - enable apb_adc use spi_dma"]
    #[inline(always)]
    pub fn apb_adc_trans(&mut self) -> ApbAdcTransW<'_, DmaConfSpec> {
        ApbAdcTransW::new(self, 31)
    }
}
#[doc = "digital saradc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_conf::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_conf::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DmaConfSpec;
impl crate::RegisterSpec for DmaConfSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dma_conf::R`](R) reader structure"]
impl crate::Readable for DmaConfSpec {}
#[doc = "`write(|w| ..)` method takes [`dma_conf::W`](W) writer structure"]
impl crate::Writable for DmaConfSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DMA_CONF to value 0xff"]
impl crate::Resettable for DmaConfSpec {
    const RESET_VALUE: u32 = 0xff;
}
