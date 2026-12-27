#[doc = "Register `config` reader"]
pub type R = crate::R<ConfigSpec>;
#[doc = "Register `config` writer"]
pub type W = crate::W<ConfigSpec>;
#[doc = "Field `spi_tx_en` reader - "]
pub type SpiTxEnR = crate::BitReader;
#[doc = "Field `spi_tx_en` writer - "]
pub type SpiTxEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `spi_rx_en` reader - "]
pub type SpiRxEnR = crate::BitReader;
#[doc = "Field `spi_rx_en` writer - "]
pub type SpiRxEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `spi_tx_finish_en` reader - "]
pub type SpiTxFinishEnR = crate::BitReader;
#[doc = "Field `spi_tx_finish_en` writer - "]
pub type SpiTxFinishEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `spi_rx_finish_en` reader - "]
pub type SpiRxFinishEnR = crate::BitReader;
#[doc = "Field `spi_rx_finish_en` writer - "]
pub type SpiRxFinishEnW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn spi_tx_en(&self) -> SpiTxEnR {
        SpiTxEnR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn spi_rx_en(&self) -> SpiRxEnR {
        SpiRxEnR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn spi_tx_finish_en(&self) -> SpiTxFinishEnR {
        SpiTxFinishEnR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn spi_rx_finish_en(&self) -> SpiRxFinishEnR {
        SpiRxFinishEnR::new(((self.bits >> 3) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn spi_tx_en(&mut self) -> SpiTxEnW<'_, ConfigSpec> {
        SpiTxEnW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn spi_rx_en(&mut self) -> SpiRxEnW<'_, ConfigSpec> {
        SpiRxEnW::new(self, 1)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn spi_tx_finish_en(&mut self) -> SpiTxFinishEnW<'_, ConfigSpec> {
        SpiTxFinishEnW::new(self, 2)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn spi_rx_finish_en(&mut self) -> SpiRxFinishEnW<'_, ConfigSpec> {
        SpiRxFinishEnW::new(self, 3)
    }
}
#[doc = "config register\n\nYou can [`read`](crate::Reg::read) this register and get [`config::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`config::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ConfigSpec;
impl crate::RegisterSpec for ConfigSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`config::R`](R) reader structure"]
impl crate::Readable for ConfigSpec {}
#[doc = "`write(|w| ..)` method takes [`config::W`](W) writer structure"]
impl crate::Writable for ConfigSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets config to value 0"]
impl crate::Resettable for ConfigSpec {}
