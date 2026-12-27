#[doc = "Register `irda_ctrl` reader"]
pub type R = crate::R<IrdaCtrlSpec>;
#[doc = "Register `irda_ctrl` writer"]
pub type W = crate::W<IrdaCtrlSpec>;
#[doc = "Field `irda_nec_en` reader - "]
pub type IrdaNecEnR = crate::BitReader;
#[doc = "Field `irda_nec_en` writer - "]
pub type IrdaNecEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `irda_polarity` reader - "]
pub type IrdaPolarityR = crate::BitReader;
#[doc = "Field `irda_polarity` writer - "]
pub type IrdaPolarityW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `uart_rx_enable` reader - "]
pub type UartRxEnableR = crate::BitReader;
#[doc = "Field `uart_rx_enable` writer - "]
pub type UartRxEnableW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `uart_len` reader - "]
pub type UartLenR = crate::FieldReader;
#[doc = "Field `uart_len` writer - "]
pub type UartLenW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `uart_par_en` reader - "]
pub type UartParEnR = crate::BitReader;
#[doc = "Field `uart_par_en` writer - "]
pub type UartParEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `uart_par_mode` reader - "]
pub type UartParModeR = crate::BitReader;
#[doc = "Field `uart_par_mode` writer - "]
pub type UartParModeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `uart_stop_len` reader - "]
pub type UartStopLenR = crate::BitReader;
#[doc = "Field `uart_stop_len` writer - "]
pub type UartStopLenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `clk_divid` reader - "]
pub type ClkDividR = crate::FieldReader<u16>;
#[doc = "Field `clk_divid` writer - "]
pub type ClkDividW<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn irda_nec_en(&self) -> IrdaNecEnR {
        IrdaNecEnR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn irda_polarity(&self) -> IrdaPolarityR {
        IrdaPolarityR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn uart_rx_enable(&self) -> UartRxEnableR {
        UartRxEnableR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bits 3:4"]
    #[inline(always)]
    pub fn uart_len(&self) -> UartLenR {
        UartLenR::new(((self.bits >> 3) & 3) as u8)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn uart_par_en(&self) -> UartParEnR {
        UartParEnR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn uart_par_mode(&self) -> UartParModeR {
        UartParModeR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn uart_stop_len(&self) -> UartStopLenR {
        UartStopLenR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bits 8:23"]
    #[inline(always)]
    pub fn clk_divid(&self) -> ClkDividR {
        ClkDividR::new(((self.bits >> 8) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn irda_nec_en(&mut self) -> IrdaNecEnW<'_, IrdaCtrlSpec> {
        IrdaNecEnW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn irda_polarity(&mut self) -> IrdaPolarityW<'_, IrdaCtrlSpec> {
        IrdaPolarityW::new(self, 1)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn uart_rx_enable(&mut self) -> UartRxEnableW<'_, IrdaCtrlSpec> {
        UartRxEnableW::new(self, 2)
    }
    #[doc = "Bits 3:4"]
    #[inline(always)]
    pub fn uart_len(&mut self) -> UartLenW<'_, IrdaCtrlSpec> {
        UartLenW::new(self, 3)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn uart_par_en(&mut self) -> UartParEnW<'_, IrdaCtrlSpec> {
        UartParEnW::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn uart_par_mode(&mut self) -> UartParModeW<'_, IrdaCtrlSpec> {
        UartParModeW::new(self, 6)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn uart_stop_len(&mut self) -> UartStopLenW<'_, IrdaCtrlSpec> {
        UartStopLenW::new(self, 7)
    }
    #[doc = "Bits 8:23"]
    #[inline(always)]
    pub fn clk_divid(&mut self) -> ClkDividW<'_, IrdaCtrlSpec> {
        ClkDividW::new(self, 8)
    }
}
#[doc = "irda_ctrl register\n\nYou can [`read`](crate::Reg::read) this register and get [`irda_ctrl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`irda_ctrl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IrdaCtrlSpec;
impl crate::RegisterSpec for IrdaCtrlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`irda_ctrl::R`](R) reader structure"]
impl crate::Readable for IrdaCtrlSpec {}
#[doc = "`write(|w| ..)` method takes [`irda_ctrl::W`](W) writer structure"]
impl crate::Writable for IrdaCtrlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets irda_ctrl to value 0"]
impl crate::Resettable for IrdaCtrlSpec {}
