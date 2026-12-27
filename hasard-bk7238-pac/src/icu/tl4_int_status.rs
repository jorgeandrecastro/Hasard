#[doc = "Register `tl4_int_status` reader"]
pub type R = crate::R<Tl4IntStatusSpec>;
#[doc = "Register `tl4_int_status` writer"]
pub type W = crate::W<Tl4IntStatusSpec>;
#[doc = "Field `tl4_uart1_status_bit` reader - "]
pub type Tl4Uart1StatusBitR = crate::BitReader;
#[doc = "Field `tl4_uart1_status_bit` writer - "]
pub type Tl4Uart1StatusBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tl4_uart2_status_bit` reader - "]
pub type Tl4Uart2StatusBitR = crate::BitReader;
#[doc = "Field `tl4_uart2_status_bit` writer - "]
pub type Tl4Uart2StatusBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tl4_i2c1_status_bit` reader - "]
pub type Tl4I2c1StatusBitR = crate::BitReader;
#[doc = "Field `tl4_i2c1_status_bit` writer - "]
pub type Tl4I2c1StatusBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tl4_irda_status_bit` reader - "]
pub type Tl4IrdaStatusBitR = crate::BitReader;
#[doc = "Field `tl4_irda_status_bit` writer - "]
pub type Tl4IrdaStatusBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tl4_i2s_pcm_status_bit` reader - "]
pub type Tl4I2sPcmStatusBitR = crate::BitReader;
#[doc = "Field `tl4_i2s_pcm_status_bit` writer - "]
pub type Tl4I2sPcmStatusBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tl4_i2c2_status_bit` reader - "]
pub type Tl4I2c2StatusBitR = crate::BitReader;
#[doc = "Field `tl4_i2c2_status_bit` writer - "]
pub type Tl4I2c2StatusBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tl4_spi_status_bit` reader - "]
pub type Tl4SpiStatusBitR = crate::BitReader;
#[doc = "Field `tl4_spi_status_bit` writer - "]
pub type Tl4SpiStatusBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tl4_gpio_status_bit` reader - "]
pub type Tl4GpioStatusBitR = crate::BitReader;
#[doc = "Field `tl4_gpio_status_bit` writer - "]
pub type Tl4GpioStatusBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tl4_reserve0_status_bit` reader - "]
pub type Tl4Reserve0StatusBitR = crate::BitReader;
#[doc = "Field `tl4_reserve0_status_bit` writer - "]
pub type Tl4Reserve0StatusBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tl4_pwm_status_bit` reader - "]
pub type Tl4PwmStatusBitR = crate::BitReader;
#[doc = "Field `tl4_pwm_status_bit` writer - "]
pub type Tl4PwmStatusBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tl4_audio_status_bit` reader - "]
pub type Tl4AudioStatusBitR = crate::BitReader;
#[doc = "Field `tl4_audio_status_bit` writer - "]
pub type Tl4AudioStatusBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tl4_saradc_status_bit` reader - "]
pub type Tl4SaradcStatusBitR = crate::BitReader;
#[doc = "Field `tl4_saradc_status_bit` writer - "]
pub type Tl4SaradcStatusBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tl4_sdio_status_bit` reader - "]
pub type Tl4SdioStatusBitR = crate::BitReader;
#[doc = "Field `tl4_sdio_status_bit` writer - "]
pub type Tl4SdioStatusBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tl4_usb_status_bit` reader - "]
pub type Tl4UsbStatusBitR = crate::BitReader;
#[doc = "Field `tl4_usb_status_bit` writer - "]
pub type Tl4UsbStatusBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tl4_fft_status_bit` reader - "]
pub type Tl4FftStatusBitR = crate::BitReader;
#[doc = "Field `tl4_fft_status_bit` writer - "]
pub type Tl4FftStatusBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tl4_reserve1_status_bit` reader - "]
pub type Tl4Reserve1StatusBitR = crate::BitReader;
#[doc = "Field `tl4_reserve1_status_bit` writer - "]
pub type Tl4Reserve1StatusBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tl4_mailbox0_status_bit` reader - "]
pub type Tl4Mailbox0StatusBitR = crate::BitReader;
#[doc = "Field `tl4_mailbox0_status_bit` writer - "]
pub type Tl4Mailbox0StatusBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tl4_mailbox1_status_bit` reader - "]
pub type Tl4Mailbox1StatusBitR = crate::BitReader;
#[doc = "Field `tl4_mailbox1_status_bit` writer - "]
pub type Tl4Mailbox1StatusBitW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn tl4_uart1_status_bit(&self) -> Tl4Uart1StatusBitR {
        Tl4Uart1StatusBitR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn tl4_uart2_status_bit(&self) -> Tl4Uart2StatusBitR {
        Tl4Uart2StatusBitR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn tl4_i2c1_status_bit(&self) -> Tl4I2c1StatusBitR {
        Tl4I2c1StatusBitR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn tl4_irda_status_bit(&self) -> Tl4IrdaStatusBitR {
        Tl4IrdaStatusBitR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn tl4_i2s_pcm_status_bit(&self) -> Tl4I2sPcmStatusBitR {
        Tl4I2sPcmStatusBitR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn tl4_i2c2_status_bit(&self) -> Tl4I2c2StatusBitR {
        Tl4I2c2StatusBitR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn tl4_spi_status_bit(&self) -> Tl4SpiStatusBitR {
        Tl4SpiStatusBitR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn tl4_gpio_status_bit(&self) -> Tl4GpioStatusBitR {
        Tl4GpioStatusBitR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn tl4_reserve0_status_bit(&self) -> Tl4Reserve0StatusBitR {
        Tl4Reserve0StatusBitR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn tl4_pwm_status_bit(&self) -> Tl4PwmStatusBitR {
        Tl4PwmStatusBitR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn tl4_audio_status_bit(&self) -> Tl4AudioStatusBitR {
        Tl4AudioStatusBitR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn tl4_saradc_status_bit(&self) -> Tl4SaradcStatusBitR {
        Tl4SaradcStatusBitR::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn tl4_sdio_status_bit(&self) -> Tl4SdioStatusBitR {
        Tl4SdioStatusBitR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn tl4_usb_status_bit(&self) -> Tl4UsbStatusBitR {
        Tl4UsbStatusBitR::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14"]
    #[inline(always)]
    pub fn tl4_fft_status_bit(&self) -> Tl4FftStatusBitR {
        Tl4FftStatusBitR::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn tl4_reserve1_status_bit(&self) -> Tl4Reserve1StatusBitR {
        Tl4Reserve1StatusBitR::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn tl4_mailbox0_status_bit(&self) -> Tl4Mailbox0StatusBitR {
        Tl4Mailbox0StatusBitR::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn tl4_mailbox1_status_bit(&self) -> Tl4Mailbox1StatusBitR {
        Tl4Mailbox1StatusBitR::new(((self.bits >> 17) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn tl4_uart1_status_bit(&mut self) -> Tl4Uart1StatusBitW<'_, Tl4IntStatusSpec> {
        Tl4Uart1StatusBitW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn tl4_uart2_status_bit(&mut self) -> Tl4Uart2StatusBitW<'_, Tl4IntStatusSpec> {
        Tl4Uart2StatusBitW::new(self, 1)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn tl4_i2c1_status_bit(&mut self) -> Tl4I2c1StatusBitW<'_, Tl4IntStatusSpec> {
        Tl4I2c1StatusBitW::new(self, 2)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn tl4_irda_status_bit(&mut self) -> Tl4IrdaStatusBitW<'_, Tl4IntStatusSpec> {
        Tl4IrdaStatusBitW::new(self, 3)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn tl4_i2s_pcm_status_bit(&mut self) -> Tl4I2sPcmStatusBitW<'_, Tl4IntStatusSpec> {
        Tl4I2sPcmStatusBitW::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn tl4_i2c2_status_bit(&mut self) -> Tl4I2c2StatusBitW<'_, Tl4IntStatusSpec> {
        Tl4I2c2StatusBitW::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn tl4_spi_status_bit(&mut self) -> Tl4SpiStatusBitW<'_, Tl4IntStatusSpec> {
        Tl4SpiStatusBitW::new(self, 6)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn tl4_gpio_status_bit(&mut self) -> Tl4GpioStatusBitW<'_, Tl4IntStatusSpec> {
        Tl4GpioStatusBitW::new(self, 7)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn tl4_reserve0_status_bit(&mut self) -> Tl4Reserve0StatusBitW<'_, Tl4IntStatusSpec> {
        Tl4Reserve0StatusBitW::new(self, 8)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn tl4_pwm_status_bit(&mut self) -> Tl4PwmStatusBitW<'_, Tl4IntStatusSpec> {
        Tl4PwmStatusBitW::new(self, 9)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn tl4_audio_status_bit(&mut self) -> Tl4AudioStatusBitW<'_, Tl4IntStatusSpec> {
        Tl4AudioStatusBitW::new(self, 10)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn tl4_saradc_status_bit(&mut self) -> Tl4SaradcStatusBitW<'_, Tl4IntStatusSpec> {
        Tl4SaradcStatusBitW::new(self, 11)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn tl4_sdio_status_bit(&mut self) -> Tl4SdioStatusBitW<'_, Tl4IntStatusSpec> {
        Tl4SdioStatusBitW::new(self, 12)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn tl4_usb_status_bit(&mut self) -> Tl4UsbStatusBitW<'_, Tl4IntStatusSpec> {
        Tl4UsbStatusBitW::new(self, 13)
    }
    #[doc = "Bit 14"]
    #[inline(always)]
    pub fn tl4_fft_status_bit(&mut self) -> Tl4FftStatusBitW<'_, Tl4IntStatusSpec> {
        Tl4FftStatusBitW::new(self, 14)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn tl4_reserve1_status_bit(&mut self) -> Tl4Reserve1StatusBitW<'_, Tl4IntStatusSpec> {
        Tl4Reserve1StatusBitW::new(self, 15)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn tl4_mailbox0_status_bit(&mut self) -> Tl4Mailbox0StatusBitW<'_, Tl4IntStatusSpec> {
        Tl4Mailbox0StatusBitW::new(self, 16)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn tl4_mailbox1_status_bit(&mut self) -> Tl4Mailbox1StatusBitW<'_, Tl4IntStatusSpec> {
        Tl4Mailbox1StatusBitW::new(self, 17)
    }
}
#[doc = "tl4_int_status register\n\nYou can [`read`](crate::Reg::read) this register and get [`tl4_int_status::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tl4_int_status::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Tl4IntStatusSpec;
impl crate::RegisterSpec for Tl4IntStatusSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`tl4_int_status::R`](R) reader structure"]
impl crate::Readable for Tl4IntStatusSpec {}
#[doc = "`write(|w| ..)` method takes [`tl4_int_status::W`](W) writer structure"]
impl crate::Writable for Tl4IntStatusSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets tl4_int_status to value 0"]
impl crate::Resettable for Tl4IntStatusSpec {}
