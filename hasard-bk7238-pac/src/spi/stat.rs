#[doc = "Register `stat` reader"]
pub type R = crate::R<StatSpec>;
#[doc = "Register `stat` writer"]
pub type W = crate::W<StatSpec>;
#[doc = "Field `txfifo_wr_read` reader - "]
pub type TxfifoWrReadR = crate::BitReader;
#[doc = "Field `txfifo_wr_read` writer - "]
pub type TxfifoWrReadW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `rxfifo_rd_read` reader - "]
pub type RxfifoRdReadR = crate::BitReader;
#[doc = "Field `rxfifo_rd_read` writer - "]
pub type RxfifoRdReadW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `txint` reader - "]
pub type TxintR = crate::BitReader;
#[doc = "Field `txint` writer - "]
pub type TxintW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `rxint` reader - "]
pub type RxintR = crate::BitReader;
#[doc = "Field `rxint` writer - "]
pub type RxintW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `spi_s_cs_up_int_status` reader - "]
pub type SpiSCsUpIntStatusR = crate::BitReader;
#[doc = "Field `spi_s_cs_up_int_status` writer - "]
pub type SpiSCsUpIntStatusW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `txovr` reader - "]
pub type TxovrR = crate::BitReader;
#[doc = "Field `txovr` writer - "]
pub type TxovrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `rxovr` reader - "]
pub type RxovrR = crate::BitReader;
#[doc = "Field `rxovr` writer - "]
pub type RxovrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tx_finish_int` reader - "]
pub type TxFinishIntR = crate::BitReader;
#[doc = "Field `tx_finish_int` writer - "]
pub type TxFinishIntW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `rx_finish_int` reader - "]
pub type RxFinishIntR = crate::BitReader;
#[doc = "Field `rx_finish_int` writer - "]
pub type RxFinishIntW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `txfifo_clr_en` reader - "]
pub type TxfifoClrEnR = crate::BitReader;
#[doc = "Field `txfifo_clr_en` writer - "]
pub type TxfifoClrEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `rxfifo_clr_en` reader - "]
pub type RxfifoClrEnR = crate::BitReader;
#[doc = "Field `rxfifo_clr_en` writer - "]
pub type RxfifoClrEnW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn txfifo_wr_read(&self) -> TxfifoWrReadR {
        TxfifoWrReadR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn rxfifo_rd_read(&self) -> RxfifoRdReadR {
        RxfifoRdReadR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn txint(&self) -> TxintR {
        TxintR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn rxint(&self) -> RxintR {
        RxintR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn spi_s_cs_up_int_status(&self) -> SpiSCsUpIntStatusR {
        SpiSCsUpIntStatusR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn txovr(&self) -> TxovrR {
        TxovrR::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn rxovr(&self) -> RxovrR {
        RxovrR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn tx_finish_int(&self) -> TxFinishIntR {
        TxFinishIntR::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14"]
    #[inline(always)]
    pub fn rx_finish_int(&self) -> RxFinishIntR {
        RxFinishIntR::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn txfifo_clr_en(&self) -> TxfifoClrEnR {
        TxfifoClrEnR::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn rxfifo_clr_en(&self) -> RxfifoClrEnR {
        RxfifoClrEnR::new(((self.bits >> 17) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn txfifo_wr_read(&mut self) -> TxfifoWrReadW<'_, StatSpec> {
        TxfifoWrReadW::new(self, 1)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn rxfifo_rd_read(&mut self) -> RxfifoRdReadW<'_, StatSpec> {
        RxfifoRdReadW::new(self, 2)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn txint(&mut self) -> TxintW<'_, StatSpec> {
        TxintW::new(self, 8)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn rxint(&mut self) -> RxintW<'_, StatSpec> {
        RxintW::new(self, 9)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn spi_s_cs_up_int_status(&mut self) -> SpiSCsUpIntStatusW<'_, StatSpec> {
        SpiSCsUpIntStatusW::new(self, 10)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn txovr(&mut self) -> TxovrW<'_, StatSpec> {
        TxovrW::new(self, 11)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn rxovr(&mut self) -> RxovrW<'_, StatSpec> {
        RxovrW::new(self, 12)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn tx_finish_int(&mut self) -> TxFinishIntW<'_, StatSpec> {
        TxFinishIntW::new(self, 13)
    }
    #[doc = "Bit 14"]
    #[inline(always)]
    pub fn rx_finish_int(&mut self) -> RxFinishIntW<'_, StatSpec> {
        RxFinishIntW::new(self, 14)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn txfifo_clr_en(&mut self) -> TxfifoClrEnW<'_, StatSpec> {
        TxfifoClrEnW::new(self, 16)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn rxfifo_clr_en(&mut self) -> RxfifoClrEnW<'_, StatSpec> {
        RxfifoClrEnW::new(self, 17)
    }
}
#[doc = "stat register\n\nYou can [`read`](crate::Reg::read) this register and get [`stat::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`stat::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct StatSpec;
impl crate::RegisterSpec for StatSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`stat::R`](R) reader structure"]
impl crate::Readable for StatSpec {}
#[doc = "`write(|w| ..)` method takes [`stat::W`](W) writer structure"]
impl crate::Writable for StatSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets stat to value 0"]
impl crate::Resettable for StatSpec {}
