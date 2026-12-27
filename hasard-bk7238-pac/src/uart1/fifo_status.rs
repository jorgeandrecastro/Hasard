#[doc = "Register `fifo_status` reader"]
pub type R = crate::R<FifoStatusSpec>;
#[doc = "Register `fifo_status` writer"]
pub type W = crate::W<FifoStatusSpec>;
#[doc = "Field `tx_fifo_count` reader - "]
pub type TxFifoCountR = crate::FieldReader;
#[doc = "Field `tx_fifo_count` writer - "]
pub type TxFifoCountW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `rx_fifo_count` reader - "]
pub type RxFifoCountR = crate::FieldReader;
#[doc = "Field `rx_fifo_count` writer - "]
pub type RxFifoCountW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `tx_fifo_full` reader - "]
pub type TxFifoFullR = crate::BitReader;
#[doc = "Field `tx_fifo_full` writer - "]
pub type TxFifoFullW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tx_fifo_empty` reader - "]
pub type TxFifoEmptyR = crate::BitReader;
#[doc = "Field `tx_fifo_empty` writer - "]
pub type TxFifoEmptyW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `rx_fifo_full` reader - "]
pub type RxFifoFullR = crate::BitReader;
#[doc = "Field `rx_fifo_full` writer - "]
pub type RxFifoFullW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `rx_fifo_empty` reader - "]
pub type RxFifoEmptyR = crate::BitReader;
#[doc = "Field `rx_fifo_empty` writer - "]
pub type RxFifoEmptyW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `fifo_wr_ready` reader - "]
pub type FifoWrReadyR = crate::BitReader;
#[doc = "Field `fifo_wr_ready` writer - "]
pub type FifoWrReadyW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `fifo_rd_ready` reader - "]
pub type FifoRdReadyR = crate::BitReader;
#[doc = "Field `fifo_rd_ready` writer - "]
pub type FifoRdReadyW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn tx_fifo_count(&self) -> TxFifoCountR {
        TxFifoCountR::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15"]
    #[inline(always)]
    pub fn rx_fifo_count(&self) -> RxFifoCountR {
        RxFifoCountR::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn tx_fifo_full(&self) -> TxFifoFullR {
        TxFifoFullR::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn tx_fifo_empty(&self) -> TxFifoEmptyR {
        TxFifoEmptyR::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18"]
    #[inline(always)]
    pub fn rx_fifo_full(&self) -> RxFifoFullR {
        RxFifoFullR::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19"]
    #[inline(always)]
    pub fn rx_fifo_empty(&self) -> RxFifoEmptyR {
        RxFifoEmptyR::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn fifo_wr_ready(&self) -> FifoWrReadyR {
        FifoWrReadyR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn fifo_rd_ready(&self) -> FifoRdReadyR {
        FifoRdReadyR::new(((self.bits >> 21) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn tx_fifo_count(&mut self) -> TxFifoCountW<'_, FifoStatusSpec> {
        TxFifoCountW::new(self, 0)
    }
    #[doc = "Bits 8:15"]
    #[inline(always)]
    pub fn rx_fifo_count(&mut self) -> RxFifoCountW<'_, FifoStatusSpec> {
        RxFifoCountW::new(self, 8)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn tx_fifo_full(&mut self) -> TxFifoFullW<'_, FifoStatusSpec> {
        TxFifoFullW::new(self, 16)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn tx_fifo_empty(&mut self) -> TxFifoEmptyW<'_, FifoStatusSpec> {
        TxFifoEmptyW::new(self, 17)
    }
    #[doc = "Bit 18"]
    #[inline(always)]
    pub fn rx_fifo_full(&mut self) -> RxFifoFullW<'_, FifoStatusSpec> {
        RxFifoFullW::new(self, 18)
    }
    #[doc = "Bit 19"]
    #[inline(always)]
    pub fn rx_fifo_empty(&mut self) -> RxFifoEmptyW<'_, FifoStatusSpec> {
        RxFifoEmptyW::new(self, 19)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn fifo_wr_ready(&mut self) -> FifoWrReadyW<'_, FifoStatusSpec> {
        FifoWrReadyW::new(self, 20)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn fifo_rd_ready(&mut self) -> FifoRdReadyW<'_, FifoStatusSpec> {
        FifoRdReadyW::new(self, 21)
    }
}
#[doc = "fifo_status register\n\nYou can [`read`](crate::Reg::read) this register and get [`fifo_status::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`fifo_status::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct FifoStatusSpec;
impl crate::RegisterSpec for FifoStatusSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`fifo_status::R`](R) reader structure"]
impl crate::Readable for FifoStatusSpec {}
#[doc = "`write(|w| ..)` method takes [`fifo_status::W`](W) writer structure"]
impl crate::Writable for FifoStatusSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets fifo_status to value 0"]
impl crate::Resettable for FifoStatusSpec {}
