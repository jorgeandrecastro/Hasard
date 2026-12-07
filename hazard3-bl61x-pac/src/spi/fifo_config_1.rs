#[doc = "Register `fifo_config_1` reader"]
pub type R = crate::R<FifoConfig1Spec>;
#[doc = "Register `fifo_config_1` writer"]
pub type W = crate::W<FifoConfig1Spec>;
#[doc = "Field `spi_tx_fifo_cnt` reader - "]
pub type SpiTxFifoCntR = crate::FieldReader;
#[doc = "Field `spi_tx_fifo_cnt` writer - "]
pub type SpiTxFifoCntW<'a, REG> = crate::FieldWriter<'a, REG, 6>;
#[doc = "Field `spi_rx_fifo_cnt` reader - "]
pub type SpiRxFifoCntR = crate::FieldReader;
#[doc = "Field `spi_rx_fifo_cnt` writer - "]
pub type SpiRxFifoCntW<'a, REG> = crate::FieldWriter<'a, REG, 6>;
#[doc = "Field `spi_tx_fifo_th` reader - "]
pub type SpiTxFifoThR = crate::FieldReader;
#[doc = "Field `spi_tx_fifo_th` writer - "]
pub type SpiTxFifoThW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Field `spi_rx_fifo_th` reader - "]
pub type SpiRxFifoThR = crate::FieldReader;
#[doc = "Field `spi_rx_fifo_th` writer - "]
pub type SpiRxFifoThW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
impl R {
    #[doc = "Bits 0:5"]
    #[inline(always)]
    pub fn spi_tx_fifo_cnt(&self) -> SpiTxFifoCntR {
        SpiTxFifoCntR::new((self.bits & 0x3f) as u8)
    }
    #[doc = "Bits 8:13"]
    #[inline(always)]
    pub fn spi_rx_fifo_cnt(&self) -> SpiRxFifoCntR {
        SpiRxFifoCntR::new(((self.bits >> 8) & 0x3f) as u8)
    }
    #[doc = "Bits 16:20"]
    #[inline(always)]
    pub fn spi_tx_fifo_th(&self) -> SpiTxFifoThR {
        SpiTxFifoThR::new(((self.bits >> 16) & 0x1f) as u8)
    }
    #[doc = "Bits 24:28"]
    #[inline(always)]
    pub fn spi_rx_fifo_th(&self) -> SpiRxFifoThR {
        SpiRxFifoThR::new(((self.bits >> 24) & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:5"]
    #[inline(always)]
    pub fn spi_tx_fifo_cnt(&mut self) -> SpiTxFifoCntW<'_, FifoConfig1Spec> {
        SpiTxFifoCntW::new(self, 0)
    }
    #[doc = "Bits 8:13"]
    #[inline(always)]
    pub fn spi_rx_fifo_cnt(&mut self) -> SpiRxFifoCntW<'_, FifoConfig1Spec> {
        SpiRxFifoCntW::new(self, 8)
    }
    #[doc = "Bits 16:20"]
    #[inline(always)]
    pub fn spi_tx_fifo_th(&mut self) -> SpiTxFifoThW<'_, FifoConfig1Spec> {
        SpiTxFifoThW::new(self, 16)
    }
    #[doc = "Bits 24:28"]
    #[inline(always)]
    pub fn spi_rx_fifo_th(&mut self) -> SpiRxFifoThW<'_, FifoConfig1Spec> {
        SpiRxFifoThW::new(self, 24)
    }
}
#[doc = "FIFO configuration register 1\n\nYou can [`read`](crate::Reg::read) this register and get [`fifo_config_1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`fifo_config_1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct FifoConfig1Spec;
impl crate::RegisterSpec for FifoConfig1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`fifo_config_1::R`](R) reader structure"]
impl crate::Readable for FifoConfig1Spec {}
#[doc = "`write(|w| ..)` method takes [`fifo_config_1::W`](W) writer structure"]
impl crate::Writable for FifoConfig1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets fifo_config_1 to value 0"]
impl crate::Resettable for FifoConfig1Spec {}
