#[doc = "Register `reg5_sta` reader"]
pub type R = crate::R<Reg5StaSpec>;
#[doc = "Register `reg5_sta` writer"]
pub type W = crate::W<Reg5StaSpec>;
#[doc = "Field `spidma_intsta_rx_timeout` reader - "]
pub type SpidmaIntstaRxTimeoutR = crate::BitReader;
#[doc = "Field `spidma_intsta_rx_timeout` writer - "]
pub type SpidmaIntstaRxTimeoutW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `spidma_intsta_timing_err` reader - "]
pub type SpidmaIntstaTimingErrR = crate::BitReader;
#[doc = "Field `spidma_intsta_timing_err` writer - "]
pub type SpidmaIntstaTimingErrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `spidma_sta_rxfifo_overflow` reader - "]
pub type SpidmaStaRxfifoOverflowR = crate::BitReader;
#[doc = "Field `spidma_sta_rxfifo_overflow` writer - "]
pub type SpidmaStaRxfifoOverflowW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `spidma_sta_txfifo_overflow` reader - "]
pub type SpidmaStaTxfifoOverflowR = crate::BitReader;
#[doc = "Field `spidma_sta_txfifo_overflow` writer - "]
pub type SpidmaStaTxfifoOverflowW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `spidma_sta_rxfifo_empty` reader - "]
pub type SpidmaStaRxfifoEmptyR = crate::BitReader;
#[doc = "Field `spidma_sta_rxfifo_empty` writer - "]
pub type SpidmaStaRxfifoEmptyW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `spidma_sta_rxfifo_full` reader - "]
pub type SpidmaStaRxfifoFullR = crate::BitReader;
#[doc = "Field `spidma_sta_rxfifo_full` writer - "]
pub type SpidmaStaRxfifoFullW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `spidma_sta_txfifo_empty` reader - "]
pub type SpidmaStaTxfifoEmptyR = crate::BitReader;
#[doc = "Field `spidma_sta_txfifo_empty` writer - "]
pub type SpidmaStaTxfifoEmptyW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `spidma_sta_txfifo_full` reader - "]
pub type SpidmaStaTxfifoFullR = crate::BitReader;
#[doc = "Field `spidma_sta_txfifo_full` writer - "]
pub type SpidmaStaTxfifoFullW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn spidma_intsta_rx_timeout(&self) -> SpidmaIntstaRxTimeoutR {
        SpidmaIntstaRxTimeoutR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn spidma_intsta_timing_err(&self) -> SpidmaIntstaTimingErrR {
        SpidmaIntstaTimingErrR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn spidma_sta_rxfifo_overflow(&self) -> SpidmaStaRxfifoOverflowR {
        SpidmaStaRxfifoOverflowR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn spidma_sta_txfifo_overflow(&self) -> SpidmaStaTxfifoOverflowR {
        SpidmaStaTxfifoOverflowR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn spidma_sta_rxfifo_empty(&self) -> SpidmaStaRxfifoEmptyR {
        SpidmaStaRxfifoEmptyR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn spidma_sta_rxfifo_full(&self) -> SpidmaStaRxfifoFullR {
        SpidmaStaRxfifoFullR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn spidma_sta_txfifo_empty(&self) -> SpidmaStaTxfifoEmptyR {
        SpidmaStaTxfifoEmptyR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn spidma_sta_txfifo_full(&self) -> SpidmaStaTxfifoFullR {
        SpidmaStaTxfifoFullR::new(((self.bits >> 7) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn spidma_intsta_rx_timeout(&mut self) -> SpidmaIntstaRxTimeoutW<'_, Reg5StaSpec> {
        SpidmaIntstaRxTimeoutW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn spidma_intsta_timing_err(&mut self) -> SpidmaIntstaTimingErrW<'_, Reg5StaSpec> {
        SpidmaIntstaTimingErrW::new(self, 1)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn spidma_sta_rxfifo_overflow(&mut self) -> SpidmaStaRxfifoOverflowW<'_, Reg5StaSpec> {
        SpidmaStaRxfifoOverflowW::new(self, 2)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn spidma_sta_txfifo_overflow(&mut self) -> SpidmaStaTxfifoOverflowW<'_, Reg5StaSpec> {
        SpidmaStaTxfifoOverflowW::new(self, 3)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn spidma_sta_rxfifo_empty(&mut self) -> SpidmaStaRxfifoEmptyW<'_, Reg5StaSpec> {
        SpidmaStaRxfifoEmptyW::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn spidma_sta_rxfifo_full(&mut self) -> SpidmaStaRxfifoFullW<'_, Reg5StaSpec> {
        SpidmaStaRxfifoFullW::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn spidma_sta_txfifo_empty(&mut self) -> SpidmaStaTxfifoEmptyW<'_, Reg5StaSpec> {
        SpidmaStaTxfifoEmptyW::new(self, 6)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn spidma_sta_txfifo_full(&mut self) -> SpidmaStaTxfifoFullW<'_, Reg5StaSpec> {
        SpidmaStaTxfifoFullW::new(self, 7)
    }
}
#[doc = "reg5_sta register\n\nYou can [`read`](crate::Reg::read) this register and get [`reg5_sta::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`reg5_sta::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Reg5StaSpec;
impl crate::RegisterSpec for Reg5StaSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`reg5_sta::R`](R) reader structure"]
impl crate::Readable for Reg5StaSpec {}
#[doc = "`write(|w| ..)` method takes [`reg5_sta::W`](W) writer structure"]
impl crate::Writable for Reg5StaSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets reg5_sta to value 0"]
impl crate::Resettable for Reg5StaSpec {}
