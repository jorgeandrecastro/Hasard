#[doc = "Register `FIFO_CONF` reader"]
pub type R = crate::R<FifoConfSpec>;
#[doc = "Register `FIFO_CONF` writer"]
pub type W = crate::W<FifoConfSpec>;
#[doc = "Field `RXFIFO_WM_THRHD` reader - reg_rxfifo_wm_thrhd"]
pub type RxfifoWmThrhdR = crate::FieldReader;
#[doc = "Field `RXFIFO_WM_THRHD` writer - reg_rxfifo_wm_thrhd"]
pub type RxfifoWmThrhdW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Field `TXFIFO_WM_THRHD` reader - reg_txfifo_wm_thrhd"]
pub type TxfifoWmThrhdR = crate::FieldReader;
#[doc = "Field `TXFIFO_WM_THRHD` writer - reg_txfifo_wm_thrhd"]
pub type TxfifoWmThrhdW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Field `NONFIFO_EN` reader - reg_nonfifo_en"]
pub type NonfifoEnR = crate::BitReader;
#[doc = "Field `NONFIFO_EN` writer - reg_nonfifo_en"]
pub type NonfifoEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FIFO_ADDR_CFG_EN` reader - reg_fifo_addr_cfg_en"]
pub type FifoAddrCfgEnR = crate::BitReader;
#[doc = "Field `FIFO_ADDR_CFG_EN` writer - reg_fifo_addr_cfg_en"]
pub type FifoAddrCfgEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `RX_FIFO_RST` reader - reg_rx_fifo_rst"]
pub type RxFifoRstR = crate::BitReader;
#[doc = "Field `RX_FIFO_RST` writer - reg_rx_fifo_rst"]
pub type RxFifoRstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `TX_FIFO_RST` reader - reg_tx_fifo_rst"]
pub type TxFifoRstR = crate::BitReader;
#[doc = "Field `TX_FIFO_RST` writer - reg_tx_fifo_rst"]
pub type TxFifoRstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FIFO_PRT_EN` reader - reg_fifo_prt_en"]
pub type FifoPrtEnR = crate::BitReader;
#[doc = "Field `FIFO_PRT_EN` writer - reg_fifo_prt_en"]
pub type FifoPrtEnW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:4 - reg_rxfifo_wm_thrhd"]
    #[inline(always)]
    pub fn rxfifo_wm_thrhd(&self) -> RxfifoWmThrhdR {
        RxfifoWmThrhdR::new((self.bits & 0x1f) as u8)
    }
    #[doc = "Bits 5:9 - reg_txfifo_wm_thrhd"]
    #[inline(always)]
    pub fn txfifo_wm_thrhd(&self) -> TxfifoWmThrhdR {
        TxfifoWmThrhdR::new(((self.bits >> 5) & 0x1f) as u8)
    }
    #[doc = "Bit 10 - reg_nonfifo_en"]
    #[inline(always)]
    pub fn nonfifo_en(&self) -> NonfifoEnR {
        NonfifoEnR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - reg_fifo_addr_cfg_en"]
    #[inline(always)]
    pub fn fifo_addr_cfg_en(&self) -> FifoAddrCfgEnR {
        FifoAddrCfgEnR::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - reg_rx_fifo_rst"]
    #[inline(always)]
    pub fn rx_fifo_rst(&self) -> RxFifoRstR {
        RxFifoRstR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - reg_tx_fifo_rst"]
    #[inline(always)]
    pub fn tx_fifo_rst(&self) -> TxFifoRstR {
        TxFifoRstR::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - reg_fifo_prt_en"]
    #[inline(always)]
    pub fn fifo_prt_en(&self) -> FifoPrtEnR {
        FifoPrtEnR::new(((self.bits >> 14) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:4 - reg_rxfifo_wm_thrhd"]
    #[inline(always)]
    pub fn rxfifo_wm_thrhd(&mut self) -> RxfifoWmThrhdW<'_, FifoConfSpec> {
        RxfifoWmThrhdW::new(self, 0)
    }
    #[doc = "Bits 5:9 - reg_txfifo_wm_thrhd"]
    #[inline(always)]
    pub fn txfifo_wm_thrhd(&mut self) -> TxfifoWmThrhdW<'_, FifoConfSpec> {
        TxfifoWmThrhdW::new(self, 5)
    }
    #[doc = "Bit 10 - reg_nonfifo_en"]
    #[inline(always)]
    pub fn nonfifo_en(&mut self) -> NonfifoEnW<'_, FifoConfSpec> {
        NonfifoEnW::new(self, 10)
    }
    #[doc = "Bit 11 - reg_fifo_addr_cfg_en"]
    #[inline(always)]
    pub fn fifo_addr_cfg_en(&mut self) -> FifoAddrCfgEnW<'_, FifoConfSpec> {
        FifoAddrCfgEnW::new(self, 11)
    }
    #[doc = "Bit 12 - reg_rx_fifo_rst"]
    #[inline(always)]
    pub fn rx_fifo_rst(&mut self) -> RxFifoRstW<'_, FifoConfSpec> {
        RxFifoRstW::new(self, 12)
    }
    #[doc = "Bit 13 - reg_tx_fifo_rst"]
    #[inline(always)]
    pub fn tx_fifo_rst(&mut self) -> TxFifoRstW<'_, FifoConfSpec> {
        TxFifoRstW::new(self, 13)
    }
    #[doc = "Bit 14 - reg_fifo_prt_en"]
    #[inline(always)]
    pub fn fifo_prt_en(&mut self) -> FifoPrtEnW<'_, FifoConfSpec> {
        FifoPrtEnW::new(self, 14)
    }
}
#[doc = "I2C_FIFO_CONF_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`fifo_conf::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`fifo_conf::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct FifoConfSpec;
impl crate::RegisterSpec for FifoConfSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`fifo_conf::R`](R) reader structure"]
impl crate::Readable for FifoConfSpec {}
#[doc = "`write(|w| ..)` method takes [`fifo_conf::W`](W) writer structure"]
impl crate::Writable for FifoConfSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets FIFO_CONF to value 0x408b"]
impl crate::Resettable for FifoConfSpec {
    const RESET_VALUE: u32 = 0x408b;
}
