#[doc = "Register `config` reader"]
pub type R = crate::R<ConfigSpec>;
#[doc = "Register `config` writer"]
pub type W = crate::W<ConfigSpec>;
#[doc = "Field `i2c1_ensmb` reader - "]
pub type I2c1EnsmbR = crate::BitReader;
#[doc = "Field `i2c1_ensmb` writer - "]
pub type I2c1EnsmbW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `i2c1_sta` reader - "]
pub type I2c1StaR = crate::BitReader;
#[doc = "Field `i2c1_sta` writer - "]
pub type I2c1StaW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `i2c1_sto` reader - "]
pub type I2c1StoR = crate::BitReader;
#[doc = "Field `i2c1_sto` writer - "]
pub type I2c1StoW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `i2c1_ack_tx` reader - "]
pub type I2c1AckTxR = crate::BitReader;
#[doc = "Field `i2c1_ack_tx` writer - "]
pub type I2c1AckTxW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `i2c1_tx_mode` reader - "]
pub type I2c1TxModeR = crate::BitReader;
#[doc = "Field `i2c1_tx_mode` writer - "]
pub type I2c1TxModeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `i2c1_freq_div` reader - "]
pub type I2c1FreqDivR = crate::FieldReader<u16>;
#[doc = "Field `i2c1_freq_div` writer - "]
pub type I2c1FreqDivW<'a, REG> = crate::FieldWriter<'a, REG, 10, u16>;
#[doc = "Field `i2c1_si` reader - "]
pub type I2c1SiR = crate::BitReader;
#[doc = "Field `i2c1_si` writer - "]
pub type I2c1SiW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `i2c1_ack_rx` reader - "]
pub type I2c1AckRxR = crate::BitReader;
#[doc = "Field `i2c1_ack_rx` writer - "]
pub type I2c1AckRxW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `i2c1_ack_req` reader - "]
pub type I2c1AckReqR = crate::BitReader;
#[doc = "Field `i2c1_ack_req` writer - "]
pub type I2c1AckReqW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `i2c1_busy` reader - "]
pub type I2c1BusyR = crate::BitReader;
#[doc = "Field `i2c1_busy` writer - "]
pub type I2c1BusyW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn i2c1_ensmb(&self) -> I2c1EnsmbR {
        I2c1EnsmbR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn i2c1_sta(&self) -> I2c1StaR {
        I2c1StaR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn i2c1_sto(&self) -> I2c1StoR {
        I2c1StoR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn i2c1_ack_tx(&self) -> I2c1AckTxR {
        I2c1AckTxR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn i2c1_tx_mode(&self) -> I2c1TxModeR {
        I2c1TxModeR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bits 6:15"]
    #[inline(always)]
    pub fn i2c1_freq_div(&self) -> I2c1FreqDivR {
        I2c1FreqDivR::new(((self.bits >> 6) & 0x03ff) as u16)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn i2c1_si(&self) -> I2c1SiR {
        I2c1SiR::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn i2c1_ack_rx(&self) -> I2c1AckRxR {
        I2c1AckRxR::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18"]
    #[inline(always)]
    pub fn i2c1_ack_req(&self) -> I2c1AckReqR {
        I2c1AckReqR::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19"]
    #[inline(always)]
    pub fn i2c1_busy(&self) -> I2c1BusyR {
        I2c1BusyR::new(((self.bits >> 19) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn i2c1_ensmb(&mut self) -> I2c1EnsmbW<'_, ConfigSpec> {
        I2c1EnsmbW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn i2c1_sta(&mut self) -> I2c1StaW<'_, ConfigSpec> {
        I2c1StaW::new(self, 1)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn i2c1_sto(&mut self) -> I2c1StoW<'_, ConfigSpec> {
        I2c1StoW::new(self, 2)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn i2c1_ack_tx(&mut self) -> I2c1AckTxW<'_, ConfigSpec> {
        I2c1AckTxW::new(self, 3)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn i2c1_tx_mode(&mut self) -> I2c1TxModeW<'_, ConfigSpec> {
        I2c1TxModeW::new(self, 4)
    }
    #[doc = "Bits 6:15"]
    #[inline(always)]
    pub fn i2c1_freq_div(&mut self) -> I2c1FreqDivW<'_, ConfigSpec> {
        I2c1FreqDivW::new(self, 6)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn i2c1_si(&mut self) -> I2c1SiW<'_, ConfigSpec> {
        I2c1SiW::new(self, 16)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn i2c1_ack_rx(&mut self) -> I2c1AckRxW<'_, ConfigSpec> {
        I2c1AckRxW::new(self, 17)
    }
    #[doc = "Bit 18"]
    #[inline(always)]
    pub fn i2c1_ack_req(&mut self) -> I2c1AckReqW<'_, ConfigSpec> {
        I2c1AckReqW::new(self, 18)
    }
    #[doc = "Bit 19"]
    #[inline(always)]
    pub fn i2c1_busy(&mut self) -> I2c1BusyW<'_, ConfigSpec> {
        I2c1BusyW::new(self, 19)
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
