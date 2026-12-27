#[doc = "Register `config` reader"]
pub type R = crate::R<ConfigSpec>;
#[doc = "Register `config` writer"]
pub type W = crate::W<ConfigSpec>;
#[doc = "Field `uart_tx_enable` reader - "]
pub type UartTxEnableR = crate::BitReader;
#[doc = "Field `uart_tx_enable` writer - "]
pub type UartTxEnableW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `uart_rx_enable` reader - "]
pub type UartRxEnableR = crate::BitReader;
#[doc = "Field `uart_rx_enable` writer - "]
pub type UartRxEnableW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `uart_irda` reader - "]
pub type UartIrdaR = crate::BitReader;
#[doc = "Field `uart_irda` writer - "]
pub type UartIrdaW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `uart_data_len` reader - "]
pub type UartDataLenR = crate::FieldReader;
#[doc = "Field `uart_data_len` writer - "]
pub type UartDataLenW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `uart_par_en` reader - "]
pub type UartParEnR = crate::BitReader;
#[doc = "Field `uart_par_en` writer - "]
pub type UartParEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `uart_par_odd_mode` reader - "]
pub type UartParOddModeR = crate::BitReader;
#[doc = "Field `uart_par_odd_mode` writer - "]
pub type UartParOddModeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `uart_stop_len_2` reader - "]
pub type UartStopLen2R = crate::BitReader;
#[doc = "Field `uart_stop_len_2` writer - "]
pub type UartStopLen2W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `uart_clk_divid` reader - "]
pub type UartClkDividR = crate::FieldReader<u16>;
#[doc = "Field `uart_clk_divid` writer - "]
pub type UartClkDividW<'a, REG> = crate::FieldWriter<'a, REG, 13, u16>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn uart_tx_enable(&self) -> UartTxEnableR {
        UartTxEnableR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn uart_rx_enable(&self) -> UartRxEnableR {
        UartRxEnableR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn uart_irda(&self) -> UartIrdaR {
        UartIrdaR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bits 3:4"]
    #[inline(always)]
    pub fn uart_data_len(&self) -> UartDataLenR {
        UartDataLenR::new(((self.bits >> 3) & 3) as u8)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn uart_par_en(&self) -> UartParEnR {
        UartParEnR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn uart_par_odd_mode(&self) -> UartParOddModeR {
        UartParOddModeR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn uart_stop_len_2(&self) -> UartStopLen2R {
        UartStopLen2R::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bits 8:20"]
    #[inline(always)]
    pub fn uart_clk_divid(&self) -> UartClkDividR {
        UartClkDividR::new(((self.bits >> 8) & 0x1fff) as u16)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn uart_tx_enable(&mut self) -> UartTxEnableW<'_, ConfigSpec> {
        UartTxEnableW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn uart_rx_enable(&mut self) -> UartRxEnableW<'_, ConfigSpec> {
        UartRxEnableW::new(self, 1)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn uart_irda(&mut self) -> UartIrdaW<'_, ConfigSpec> {
        UartIrdaW::new(self, 2)
    }
    #[doc = "Bits 3:4"]
    #[inline(always)]
    pub fn uart_data_len(&mut self) -> UartDataLenW<'_, ConfigSpec> {
        UartDataLenW::new(self, 3)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn uart_par_en(&mut self) -> UartParEnW<'_, ConfigSpec> {
        UartParEnW::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn uart_par_odd_mode(&mut self) -> UartParOddModeW<'_, ConfigSpec> {
        UartParOddModeW::new(self, 6)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn uart_stop_len_2(&mut self) -> UartStopLen2W<'_, ConfigSpec> {
        UartStopLen2W::new(self, 7)
    }
    #[doc = "Bits 8:20"]
    #[inline(always)]
    pub fn uart_clk_divid(&mut self) -> UartClkDividW<'_, ConfigSpec> {
        UartClkDividW::new(self, 8)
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
