#[doc = "Register `sta` reader"]
pub type R = crate::R<StaSpec>;
#[doc = "Register `sta` writer"]
pub type W = crate::W<StaSpec>;
#[doc = "Field `i2c2_smbus_si` reader - "]
pub type I2c2SmbusSiR = crate::BitReader;
#[doc = "Field `i2c2_smbus_si` writer - "]
pub type I2c2SmbusSiW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `i2c2_scl_timeout` reader - "]
pub type I2c2SclTimeoutR = crate::BitReader;
#[doc = "Field `i2c2_scl_timeout` writer - "]
pub type I2c2SclTimeoutW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `i2c2_arb_lost` reader - "]
pub type I2c2ArbLostR = crate::BitReader;
#[doc = "Field `i2c2_arb_lost` writer - "]
pub type I2c2ArbLostW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `i2c2_rxfifo_empty` reader - "]
pub type I2c2RxfifoEmptyR = crate::BitReader;
#[doc = "Field `i2c2_rxfifo_empty` writer - "]
pub type I2c2RxfifoEmptyW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `i2c2_txfifo_full` reader - "]
pub type I2c2TxfifoFullR = crate::BitReader;
#[doc = "Field `i2c2_txfifo_full` writer - "]
pub type I2c2TxfifoFullW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `i2c2_int_mode` reader - "]
pub type I2c2IntModeR = crate::FieldReader;
#[doc = "Field `i2c2_int_mode` writer - "]
pub type I2c2IntModeW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `i2c2_smbus_ack` reader - "]
pub type I2c2SmbusAckR = crate::BitReader;
#[doc = "Field `i2c2_smbus_ack` writer - "]
pub type I2c2SmbusAckW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `i2c2_smbus_stop` reader - "]
pub type I2c2SmbusStopR = crate::BitReader;
#[doc = "Field `i2c2_smbus_stop` writer - "]
pub type I2c2SmbusStopW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `i2c2_smbus_sta` reader - "]
pub type I2c2SmbusStaR = crate::BitReader;
#[doc = "Field `i2c2_smbus_sta` writer - "]
pub type I2c2SmbusStaW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `i2c2_addr_match` reader - "]
pub type I2c2AddrMatchR = crate::BitReader;
#[doc = "Field `i2c2_addr_match` writer - "]
pub type I2c2AddrMatchW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `i2c2_ack_req` reader - "]
pub type I2c2AckReqR = crate::BitReader;
#[doc = "Field `i2c2_ack_req` writer - "]
pub type I2c2AckReqW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `i2c2_tx_mode` reader - "]
pub type I2c2TxModeR = crate::BitReader;
#[doc = "Field `i2c2_tx_mode` writer - "]
pub type I2c2TxModeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `i2c2_master` reader - "]
pub type I2c2MasterR = crate::BitReader;
#[doc = "Field `i2c2_master` writer - "]
pub type I2c2MasterW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `i2c2_busy` reader - "]
pub type I2c2BusyR = crate::BitReader;
#[doc = "Field `i2c2_busy` writer - "]
pub type I2c2BusyW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn i2c2_smbus_si(&self) -> I2c2SmbusSiR {
        I2c2SmbusSiR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn i2c2_scl_timeout(&self) -> I2c2SclTimeoutR {
        I2c2SclTimeoutR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn i2c2_arb_lost(&self) -> I2c2ArbLostR {
        I2c2ArbLostR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn i2c2_rxfifo_empty(&self) -> I2c2RxfifoEmptyR {
        I2c2RxfifoEmptyR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn i2c2_txfifo_full(&self) -> I2c2TxfifoFullR {
        I2c2TxfifoFullR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bits 6:7"]
    #[inline(always)]
    pub fn i2c2_int_mode(&self) -> I2c2IntModeR {
        I2c2IntModeR::new(((self.bits >> 6) & 3) as u8)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn i2c2_smbus_ack(&self) -> I2c2SmbusAckR {
        I2c2SmbusAckR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn i2c2_smbus_stop(&self) -> I2c2SmbusStopR {
        I2c2SmbusStopR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn i2c2_smbus_sta(&self) -> I2c2SmbusStaR {
        I2c2SmbusStaR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn i2c2_addr_match(&self) -> I2c2AddrMatchR {
        I2c2AddrMatchR::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn i2c2_ack_req(&self) -> I2c2AckReqR {
        I2c2AckReqR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn i2c2_tx_mode(&self) -> I2c2TxModeR {
        I2c2TxModeR::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14"]
    #[inline(always)]
    pub fn i2c2_master(&self) -> I2c2MasterR {
        I2c2MasterR::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn i2c2_busy(&self) -> I2c2BusyR {
        I2c2BusyR::new(((self.bits >> 15) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn i2c2_smbus_si(&mut self) -> I2c2SmbusSiW<'_, StaSpec> {
        I2c2SmbusSiW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn i2c2_scl_timeout(&mut self) -> I2c2SclTimeoutW<'_, StaSpec> {
        I2c2SclTimeoutW::new(self, 1)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn i2c2_arb_lost(&mut self) -> I2c2ArbLostW<'_, StaSpec> {
        I2c2ArbLostW::new(self, 3)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn i2c2_rxfifo_empty(&mut self) -> I2c2RxfifoEmptyW<'_, StaSpec> {
        I2c2RxfifoEmptyW::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn i2c2_txfifo_full(&mut self) -> I2c2TxfifoFullW<'_, StaSpec> {
        I2c2TxfifoFullW::new(self, 5)
    }
    #[doc = "Bits 6:7"]
    #[inline(always)]
    pub fn i2c2_int_mode(&mut self) -> I2c2IntModeW<'_, StaSpec> {
        I2c2IntModeW::new(self, 6)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn i2c2_smbus_ack(&mut self) -> I2c2SmbusAckW<'_, StaSpec> {
        I2c2SmbusAckW::new(self, 8)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn i2c2_smbus_stop(&mut self) -> I2c2SmbusStopW<'_, StaSpec> {
        I2c2SmbusStopW::new(self, 9)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn i2c2_smbus_sta(&mut self) -> I2c2SmbusStaW<'_, StaSpec> {
        I2c2SmbusStaW::new(self, 10)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn i2c2_addr_match(&mut self) -> I2c2AddrMatchW<'_, StaSpec> {
        I2c2AddrMatchW::new(self, 11)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn i2c2_ack_req(&mut self) -> I2c2AckReqW<'_, StaSpec> {
        I2c2AckReqW::new(self, 12)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn i2c2_tx_mode(&mut self) -> I2c2TxModeW<'_, StaSpec> {
        I2c2TxModeW::new(self, 13)
    }
    #[doc = "Bit 14"]
    #[inline(always)]
    pub fn i2c2_master(&mut self) -> I2c2MasterW<'_, StaSpec> {
        I2c2MasterW::new(self, 14)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn i2c2_busy(&mut self) -> I2c2BusyW<'_, StaSpec> {
        I2c2BusyW::new(self, 15)
    }
}
#[doc = "sta register\n\nYou can [`read`](crate::Reg::read) this register and get [`sta::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`sta::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct StaSpec;
impl crate::RegisterSpec for StaSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`sta::R`](R) reader structure"]
impl crate::Readable for StaSpec {}
#[doc = "`write(|w| ..)` method takes [`sta::W`](W) writer structure"]
impl crate::Writable for StaSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets sta to value 0"]
impl crate::Resettable for StaSpec {}
