#[doc = "Register `DMA_APBPERI_ADC_DAC_PMS_CONSTRAIN_0` reader"]
pub type R = crate::R<DmaApbperiAdcDacPmsConstrain0Spec>;
#[doc = "Register `DMA_APBPERI_ADC_DAC_PMS_CONSTRAIN_0` writer"]
pub type W = crate::W<DmaApbperiAdcDacPmsConstrain0Spec>;
#[doc = "Field `DMA_APBPERI_ADC_DAC_PMS_CONSTRAIN_LOCK` reader - dma_apbperi_adc_dac_pms_constrain_lock"]
pub type DmaApbperiAdcDacPmsConstrainLockR = crate::BitReader;
#[doc = "Field `DMA_APBPERI_ADC_DAC_PMS_CONSTRAIN_LOCK` writer - dma_apbperi_adc_dac_pms_constrain_lock"]
pub type DmaApbperiAdcDacPmsConstrainLockW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - dma_apbperi_adc_dac_pms_constrain_lock"]
    #[inline(always)]
    pub fn dma_apbperi_adc_dac_pms_constrain_lock(&self) -> DmaApbperiAdcDacPmsConstrainLockR {
        DmaApbperiAdcDacPmsConstrainLockR::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - dma_apbperi_adc_dac_pms_constrain_lock"]
    #[inline(always)]
    pub fn dma_apbperi_adc_dac_pms_constrain_lock(
        &mut self,
    ) -> DmaApbperiAdcDacPmsConstrainLockW<'_, DmaApbperiAdcDacPmsConstrain0Spec> {
        DmaApbperiAdcDacPmsConstrainLockW::new(self, 0)
    }
}
#[doc = "SENSITIVE_DMA_APBPERI_ADC_DAC_PMS_CONSTRAIN_0_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_apbperi_adc_dac_pms_constrain_0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_apbperi_adc_dac_pms_constrain_0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DmaApbperiAdcDacPmsConstrain0Spec;
impl crate::RegisterSpec for DmaApbperiAdcDacPmsConstrain0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dma_apbperi_adc_dac_pms_constrain_0::R`](R) reader structure"]
impl crate::Readable for DmaApbperiAdcDacPmsConstrain0Spec {}
#[doc = "`write(|w| ..)` method takes [`dma_apbperi_adc_dac_pms_constrain_0::W`](W) writer structure"]
impl crate::Writable for DmaApbperiAdcDacPmsConstrain0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DMA_APBPERI_ADC_DAC_PMS_CONSTRAIN_0 to value 0"]
impl crate::Resettable for DmaApbperiAdcDacPmsConstrain0Spec {}
