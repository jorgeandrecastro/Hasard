#[doc = "Register `state` reader"]
pub type R = crate::R<StateSpec>;
#[doc = "Register `state` writer"]
pub type W = crate::W<StateSpec>;
#[doc = "Field `saradc_adc_fifo_level` reader - "]
pub type SaradcAdcFifoLevelR = crate::FieldReader;
#[doc = "Field `saradc_adc_fifo_level` writer - "]
pub type SaradcAdcFifoLevelW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `saradc_adc_fifo_int_enable` reader - "]
pub type SaradcAdcFifoIntEnableR = crate::BitReader;
#[doc = "Field `saradc_adc_fifo_int_enable` writer - "]
pub type SaradcAdcFifoIntEnableW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `saradc_adc_fifo_int_state` reader - "]
pub type SaradcAdcFifoIntStateR = crate::BitReader;
#[doc = "Field `saradc_adc_fifo_int_state` writer - "]
pub type SaradcAdcFifoIntStateW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `saradc_adc_conv_int_enable` reader - "]
pub type SaradcAdcConvIntEnableR = crate::BitReader;
#[doc = "Field `saradc_adc_conv_int_enable` writer - "]
pub type SaradcAdcConvIntEnableW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `saradc_adc_conv_done_state` reader - "]
pub type SaradcAdcConvDoneStateR = crate::BitReader;
#[doc = "Field `saradc_adc_conv_done_state` writer - "]
pub type SaradcAdcConvDoneStateW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `saradc_adc_timeout_int_enable` reader - "]
pub type SaradcAdcTimeoutIntEnableR = crate::BitReader;
#[doc = "Field `saradc_adc_timeout_int_enable` writer - "]
pub type SaradcAdcTimeoutIntEnableW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `saradc_adc_timeout_int_state` reader - "]
pub type SaradcAdcTimeoutIntStateR = crate::BitReader;
#[doc = "Field `saradc_adc_timeout_int_state` writer - "]
pub type SaradcAdcTimeoutIntStateW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `saradc_adc_fifo_enable` reader - "]
pub type SaradcAdcFifoEnableR = crate::BitReader;
#[doc = "Field `saradc_adc_fifo_enable` writer - "]
pub type SaradcAdcFifoEnableW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `saradc_adc_fifo_empty` reader - "]
pub type SaradcAdcFifoEmptyR = crate::BitReader;
#[doc = "Field `saradc_adc_fifo_empty` writer - "]
pub type SaradcAdcFifoEmptyW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `saradc_adc_fifo_full` reader - "]
pub type SaradcAdcFifoFullR = crate::BitReader;
#[doc = "Field `saradc_adc_fifo_full` writer - "]
pub type SaradcAdcFifoFullW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:2"]
    #[inline(always)]
    pub fn saradc_adc_fifo_level(&self) -> SaradcAdcFifoLevelR {
        SaradcAdcFifoLevelR::new((self.bits & 7) as u8)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn saradc_adc_fifo_int_enable(&self) -> SaradcAdcFifoIntEnableR {
        SaradcAdcFifoIntEnableR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn saradc_adc_fifo_int_state(&self) -> SaradcAdcFifoIntStateR {
        SaradcAdcFifoIntStateR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 14"]
    #[inline(always)]
    pub fn saradc_adc_conv_int_enable(&self) -> SaradcAdcConvIntEnableR {
        SaradcAdcConvIntEnableR::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn saradc_adc_conv_done_state(&self) -> SaradcAdcConvDoneStateR {
        SaradcAdcConvDoneStateR::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn saradc_adc_timeout_int_enable(&self) -> SaradcAdcTimeoutIntEnableR {
        SaradcAdcTimeoutIntEnableR::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn saradc_adc_timeout_int_state(&self) -> SaradcAdcTimeoutIntStateR {
        SaradcAdcTimeoutIntStateR::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 29"]
    #[inline(always)]
    pub fn saradc_adc_fifo_enable(&self) -> SaradcAdcFifoEnableR {
        SaradcAdcFifoEnableR::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30"]
    #[inline(always)]
    pub fn saradc_adc_fifo_empty(&self) -> SaradcAdcFifoEmptyR {
        SaradcAdcFifoEmptyR::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn saradc_adc_fifo_full(&self) -> SaradcAdcFifoFullR {
        SaradcAdcFifoFullR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:2"]
    #[inline(always)]
    pub fn saradc_adc_fifo_level(&mut self) -> SaradcAdcFifoLevelW<'_, StateSpec> {
        SaradcAdcFifoLevelW::new(self, 0)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn saradc_adc_fifo_int_enable(&mut self) -> SaradcAdcFifoIntEnableW<'_, StateSpec> {
        SaradcAdcFifoIntEnableW::new(self, 3)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn saradc_adc_fifo_int_state(&mut self) -> SaradcAdcFifoIntStateW<'_, StateSpec> {
        SaradcAdcFifoIntStateW::new(self, 4)
    }
    #[doc = "Bit 14"]
    #[inline(always)]
    pub fn saradc_adc_conv_int_enable(&mut self) -> SaradcAdcConvIntEnableW<'_, StateSpec> {
        SaradcAdcConvIntEnableW::new(self, 14)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn saradc_adc_conv_done_state(&mut self) -> SaradcAdcConvDoneStateW<'_, StateSpec> {
        SaradcAdcConvDoneStateW::new(self, 15)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn saradc_adc_timeout_int_enable(&mut self) -> SaradcAdcTimeoutIntEnableW<'_, StateSpec> {
        SaradcAdcTimeoutIntEnableW::new(self, 16)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn saradc_adc_timeout_int_state(&mut self) -> SaradcAdcTimeoutIntStateW<'_, StateSpec> {
        SaradcAdcTimeoutIntStateW::new(self, 17)
    }
    #[doc = "Bit 29"]
    #[inline(always)]
    pub fn saradc_adc_fifo_enable(&mut self) -> SaradcAdcFifoEnableW<'_, StateSpec> {
        SaradcAdcFifoEnableW::new(self, 29)
    }
    #[doc = "Bit 30"]
    #[inline(always)]
    pub fn saradc_adc_fifo_empty(&mut self) -> SaradcAdcFifoEmptyW<'_, StateSpec> {
        SaradcAdcFifoEmptyW::new(self, 30)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn saradc_adc_fifo_full(&mut self) -> SaradcAdcFifoFullW<'_, StateSpec> {
        SaradcAdcFifoFullW::new(self, 31)
    }
}
#[doc = "state register\n\nYou can [`read`](crate::Reg::read) this register and get [`state::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`state::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct StateSpec;
impl crate::RegisterSpec for StateSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`state::R`](R) reader structure"]
impl crate::Readable for StateSpec {}
#[doc = "`write(|w| ..)` method takes [`state::W`](W) writer structure"]
impl crate::Writable for StateSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets state to value 0"]
impl crate::Resettable for StateSpec {}
