#[doc = "Register `fifo_config_0` reader"]
pub type R = crate::R<FifoConfig0Spec>;
#[doc = "Register `fifo_config_0` writer"]
pub type W = crate::W<FifoConfig0Spec>;
#[doc = "Field `spi_dma_tx_en` reader - "]
pub type SpiDmaTxEnR = crate::BitReader;
#[doc = "Field `spi_dma_tx_en` writer - "]
pub type SpiDmaTxEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `spi_dma_rx_en` reader - "]
pub type SpiDmaRxEnR = crate::BitReader;
#[doc = "Field `spi_dma_rx_en` writer - "]
pub type SpiDmaRxEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `spi_tx_fifo_clr` reader - "]
pub type SpiTxFifoClrR = crate::BitReader;
#[doc = "Field `spi_tx_fifo_clr` writer - "]
pub type SpiTxFifoClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `spi_rx_fifo_clr` reader - "]
pub type SpiRxFifoClrR = crate::BitReader;
#[doc = "Field `spi_rx_fifo_clr` writer - "]
pub type SpiRxFifoClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `spi_tx_fifo_overflow` reader - "]
pub type SpiTxFifoOverflowR = crate::BitReader;
#[doc = "Field `spi_tx_fifo_overflow` writer - "]
pub type SpiTxFifoOverflowW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `spi_tx_fifo_underflow` reader - "]
pub type SpiTxFifoUnderflowR = crate::BitReader;
#[doc = "Field `spi_tx_fifo_underflow` writer - "]
pub type SpiTxFifoUnderflowW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `spi_rx_fifo_overflow` reader - "]
pub type SpiRxFifoOverflowR = crate::BitReader;
#[doc = "Field `spi_rx_fifo_overflow` writer - "]
pub type SpiRxFifoOverflowW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `spi_rx_fifo_underflow` reader - "]
pub type SpiRxFifoUnderflowR = crate::BitReader;
#[doc = "Field `spi_rx_fifo_underflow` writer - "]
pub type SpiRxFifoUnderflowW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn spi_dma_tx_en(&self) -> SpiDmaTxEnR {
        SpiDmaTxEnR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn spi_dma_rx_en(&self) -> SpiDmaRxEnR {
        SpiDmaRxEnR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn spi_tx_fifo_clr(&self) -> SpiTxFifoClrR {
        SpiTxFifoClrR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn spi_rx_fifo_clr(&self) -> SpiRxFifoClrR {
        SpiRxFifoClrR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn spi_tx_fifo_overflow(&self) -> SpiTxFifoOverflowR {
        SpiTxFifoOverflowR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn spi_tx_fifo_underflow(&self) -> SpiTxFifoUnderflowR {
        SpiTxFifoUnderflowR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn spi_rx_fifo_overflow(&self) -> SpiRxFifoOverflowR {
        SpiRxFifoOverflowR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn spi_rx_fifo_underflow(&self) -> SpiRxFifoUnderflowR {
        SpiRxFifoUnderflowR::new(((self.bits >> 7) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn spi_dma_tx_en(&mut self) -> SpiDmaTxEnW<'_, FifoConfig0Spec> {
        SpiDmaTxEnW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn spi_dma_rx_en(&mut self) -> SpiDmaRxEnW<'_, FifoConfig0Spec> {
        SpiDmaRxEnW::new(self, 1)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn spi_tx_fifo_clr(&mut self) -> SpiTxFifoClrW<'_, FifoConfig0Spec> {
        SpiTxFifoClrW::new(self, 2)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn spi_rx_fifo_clr(&mut self) -> SpiRxFifoClrW<'_, FifoConfig0Spec> {
        SpiRxFifoClrW::new(self, 3)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn spi_tx_fifo_overflow(&mut self) -> SpiTxFifoOverflowW<'_, FifoConfig0Spec> {
        SpiTxFifoOverflowW::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn spi_tx_fifo_underflow(&mut self) -> SpiTxFifoUnderflowW<'_, FifoConfig0Spec> {
        SpiTxFifoUnderflowW::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn spi_rx_fifo_overflow(&mut self) -> SpiRxFifoOverflowW<'_, FifoConfig0Spec> {
        SpiRxFifoOverflowW::new(self, 6)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn spi_rx_fifo_underflow(&mut self) -> SpiRxFifoUnderflowW<'_, FifoConfig0Spec> {
        SpiRxFifoUnderflowW::new(self, 7)
    }
}
#[doc = "FIFO configuration register 0\n\nYou can [`read`](crate::Reg::read) this register and get [`fifo_config_0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`fifo_config_0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct FifoConfig0Spec;
impl crate::RegisterSpec for FifoConfig0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`fifo_config_0::R`](R) reader structure"]
impl crate::Readable for FifoConfig0Spec {}
#[doc = "`write(|w| ..)` method takes [`fifo_config_0::W`](W) writer structure"]
impl crate::Writable for FifoConfig0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets fifo_config_0 to value 0"]
impl crate::Resettable for FifoConfig0Spec {}
