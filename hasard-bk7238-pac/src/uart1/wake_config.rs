#[doc = "Register `wake_config` reader"]
pub type R = crate::R<WakeConfigSpec>;
#[doc = "Register `wake_config` writer"]
pub type W = crate::W<WakeConfigSpec>;
#[doc = "Field `uart_wake_count` reader - "]
pub type UartWakeCountR = crate::FieldReader<u16>;
#[doc = "Field `uart_wake_count` writer - "]
pub type UartWakeCountW<'a, REG> = crate::FieldWriter<'a, REG, 10, u16>;
#[doc = "Field `uart_txd_wait_cnt` reader - "]
pub type UartTxdWaitCntR = crate::FieldReader<u16>;
#[doc = "Field `uart_txd_wait_cnt` writer - "]
pub type UartTxdWaitCntW<'a, REG> = crate::FieldWriter<'a, REG, 10, u16>;
#[doc = "Field `uart_rxd_wake_en` reader - "]
pub type UartRxdWakeEnR = crate::BitReader;
#[doc = "Field `uart_rxd_wake_en` writer - "]
pub type UartRxdWakeEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `uart_txd_wake_en` reader - "]
pub type UartTxdWakeEnR = crate::BitReader;
#[doc = "Field `uart_txd_wake_en` writer - "]
pub type UartTxdWakeEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `rxd_negedge_wake_en` reader - "]
pub type RxdNegedgeWakeEnR = crate::BitReader;
#[doc = "Field `rxd_negedge_wake_en` writer - "]
pub type RxdNegedgeWakeEnW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:9"]
    #[inline(always)]
    pub fn uart_wake_count(&self) -> UartWakeCountR {
        UartWakeCountR::new((self.bits & 0x03ff) as u16)
    }
    #[doc = "Bits 10:19"]
    #[inline(always)]
    pub fn uart_txd_wait_cnt(&self) -> UartTxdWaitCntR {
        UartTxdWaitCntR::new(((self.bits >> 10) & 0x03ff) as u16)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn uart_rxd_wake_en(&self) -> UartRxdWakeEnR {
        UartRxdWakeEnR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn uart_txd_wake_en(&self) -> UartTxdWakeEnR {
        UartTxdWakeEnR::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn rxd_negedge_wake_en(&self) -> RxdNegedgeWakeEnR {
        RxdNegedgeWakeEnR::new(((self.bits >> 22) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:9"]
    #[inline(always)]
    pub fn uart_wake_count(&mut self) -> UartWakeCountW<'_, WakeConfigSpec> {
        UartWakeCountW::new(self, 0)
    }
    #[doc = "Bits 10:19"]
    #[inline(always)]
    pub fn uart_txd_wait_cnt(&mut self) -> UartTxdWaitCntW<'_, WakeConfigSpec> {
        UartTxdWaitCntW::new(self, 10)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn uart_rxd_wake_en(&mut self) -> UartRxdWakeEnW<'_, WakeConfigSpec> {
        UartRxdWakeEnW::new(self, 20)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn uart_txd_wake_en(&mut self) -> UartTxdWakeEnW<'_, WakeConfigSpec> {
        UartTxdWakeEnW::new(self, 21)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn rxd_negedge_wake_en(&mut self) -> RxdNegedgeWakeEnW<'_, WakeConfigSpec> {
        RxdNegedgeWakeEnW::new(self, 22)
    }
}
#[doc = "wake_config register\n\nYou can [`read`](crate::Reg::read) this register and get [`wake_config::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wake_config::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct WakeConfigSpec;
impl crate::RegisterSpec for WakeConfigSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`wake_config::R`](R) reader structure"]
impl crate::Readable for WakeConfigSpec {}
#[doc = "`write(|w| ..)` method takes [`wake_config::W`](W) writer structure"]
impl crate::Writable for WakeConfigSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets wake_config to value 0"]
impl crate::Resettable for WakeConfigSpec {}
