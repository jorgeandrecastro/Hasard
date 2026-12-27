#[doc = "Register `tl4_int_en` reader"]
pub type R = crate::R<Tl4IntEnSpec>;
#[doc = "Register `tl4_int_en` writer"]
pub type W = crate::W<Tl4IntEnSpec>;
#[doc = "Field `tl4_int_en_uart1_bit` reader - "]
pub type Tl4IntEnUart1BitR = crate::BitReader;
#[doc = "Field `tl4_int_en_uart1_bit` writer - "]
pub type Tl4IntEnUart1BitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tl4_int_en_uart2_bit` reader - "]
pub type Tl4IntEnUart2BitR = crate::BitReader;
#[doc = "Field `tl4_int_en_uart2_bit` writer - "]
pub type Tl4IntEnUart2BitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tl4_int_en_i2c1_bit` reader - "]
pub type Tl4IntEnI2c1BitR = crate::BitReader;
#[doc = "Field `tl4_int_en_i2c1_bit` writer - "]
pub type Tl4IntEnI2c1BitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tl4_int_en_irda_bit` reader - "]
pub type Tl4IntEnIrdaBitR = crate::BitReader;
#[doc = "Field `tl4_int_en_irda_bit` writer - "]
pub type Tl4IntEnIrdaBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tl4_int_en_i2s_pcm_bit` reader - "]
pub type Tl4IntEnI2sPcmBitR = crate::BitReader;
#[doc = "Field `tl4_int_en_i2s_pcm_bit` writer - "]
pub type Tl4IntEnI2sPcmBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tl4_int_en_i2c2_bit` reader - "]
pub type Tl4IntEnI2c2BitR = crate::BitReader;
#[doc = "Field `tl4_int_en_i2c2_bit` writer - "]
pub type Tl4IntEnI2c2BitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tl4_int_en_spi_bit` reader - "]
pub type Tl4IntEnSpiBitR = crate::BitReader;
#[doc = "Field `tl4_int_en_spi_bit` writer - "]
pub type Tl4IntEnSpiBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tl4_int_en_gpio_bit` reader - "]
pub type Tl4IntEnGpioBitR = crate::BitReader;
#[doc = "Field `tl4_int_en_gpio_bit` writer - "]
pub type Tl4IntEnGpioBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tl4_int_en_reserve0_bit` reader - "]
pub type Tl4IntEnReserve0BitR = crate::BitReader;
#[doc = "Field `tl4_int_en_reserve0_bit` writer - "]
pub type Tl4IntEnReserve0BitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tl4_int_en_pwm_bit` reader - "]
pub type Tl4IntEnPwmBitR = crate::BitReader;
#[doc = "Field `tl4_int_en_pwm_bit` writer - "]
pub type Tl4IntEnPwmBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tl4_int_en_audio_bit` reader - "]
pub type Tl4IntEnAudioBitR = crate::BitReader;
#[doc = "Field `tl4_int_en_audio_bit` writer - "]
pub type Tl4IntEnAudioBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tl4_int_en_saradc_bit` reader - "]
pub type Tl4IntEnSaradcBitR = crate::BitReader;
#[doc = "Field `tl4_int_en_saradc_bit` writer - "]
pub type Tl4IntEnSaradcBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tl4_int_en_sdio_bit` reader - "]
pub type Tl4IntEnSdioBitR = crate::BitReader;
#[doc = "Field `tl4_int_en_sdio_bit` writer - "]
pub type Tl4IntEnSdioBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tl4_int_en_usb_bit` reader - "]
pub type Tl4IntEnUsbBitR = crate::BitReader;
#[doc = "Field `tl4_int_en_usb_bit` writer - "]
pub type Tl4IntEnUsbBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tl4_int_en_fft_bit` reader - "]
pub type Tl4IntEnFftBitR = crate::BitReader;
#[doc = "Field `tl4_int_en_fft_bit` writer - "]
pub type Tl4IntEnFftBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tl4_int_en_reserve1_bit` reader - "]
pub type Tl4IntEnReserve1BitR = crate::BitReader;
#[doc = "Field `tl4_int_en_reserve1_bit` writer - "]
pub type Tl4IntEnReserve1BitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tl4_int_en_mailbox0_bit` reader - "]
pub type Tl4IntEnMailbox0BitR = crate::BitReader;
#[doc = "Field `tl4_int_en_mailbox0_bit` writer - "]
pub type Tl4IntEnMailbox0BitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tl4_int_en_mailbox1_bit` reader - "]
pub type Tl4IntEnMailbox1BitR = crate::BitReader;
#[doc = "Field `tl4_int_en_mailbox1_bit` writer - "]
pub type Tl4IntEnMailbox1BitW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn tl4_int_en_uart1_bit(&self) -> Tl4IntEnUart1BitR {
        Tl4IntEnUart1BitR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn tl4_int_en_uart2_bit(&self) -> Tl4IntEnUart2BitR {
        Tl4IntEnUart2BitR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn tl4_int_en_i2c1_bit(&self) -> Tl4IntEnI2c1BitR {
        Tl4IntEnI2c1BitR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn tl4_int_en_irda_bit(&self) -> Tl4IntEnIrdaBitR {
        Tl4IntEnIrdaBitR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn tl4_int_en_i2s_pcm_bit(&self) -> Tl4IntEnI2sPcmBitR {
        Tl4IntEnI2sPcmBitR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn tl4_int_en_i2c2_bit(&self) -> Tl4IntEnI2c2BitR {
        Tl4IntEnI2c2BitR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn tl4_int_en_spi_bit(&self) -> Tl4IntEnSpiBitR {
        Tl4IntEnSpiBitR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn tl4_int_en_gpio_bit(&self) -> Tl4IntEnGpioBitR {
        Tl4IntEnGpioBitR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn tl4_int_en_reserve0_bit(&self) -> Tl4IntEnReserve0BitR {
        Tl4IntEnReserve0BitR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn tl4_int_en_pwm_bit(&self) -> Tl4IntEnPwmBitR {
        Tl4IntEnPwmBitR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn tl4_int_en_audio_bit(&self) -> Tl4IntEnAudioBitR {
        Tl4IntEnAudioBitR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn tl4_int_en_saradc_bit(&self) -> Tl4IntEnSaradcBitR {
        Tl4IntEnSaradcBitR::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn tl4_int_en_sdio_bit(&self) -> Tl4IntEnSdioBitR {
        Tl4IntEnSdioBitR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn tl4_int_en_usb_bit(&self) -> Tl4IntEnUsbBitR {
        Tl4IntEnUsbBitR::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14"]
    #[inline(always)]
    pub fn tl4_int_en_fft_bit(&self) -> Tl4IntEnFftBitR {
        Tl4IntEnFftBitR::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn tl4_int_en_reserve1_bit(&self) -> Tl4IntEnReserve1BitR {
        Tl4IntEnReserve1BitR::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn tl4_int_en_mailbox0_bit(&self) -> Tl4IntEnMailbox0BitR {
        Tl4IntEnMailbox0BitR::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn tl4_int_en_mailbox1_bit(&self) -> Tl4IntEnMailbox1BitR {
        Tl4IntEnMailbox1BitR::new(((self.bits >> 17) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn tl4_int_en_uart1_bit(&mut self) -> Tl4IntEnUart1BitW<'_, Tl4IntEnSpec> {
        Tl4IntEnUart1BitW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn tl4_int_en_uart2_bit(&mut self) -> Tl4IntEnUart2BitW<'_, Tl4IntEnSpec> {
        Tl4IntEnUart2BitW::new(self, 1)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn tl4_int_en_i2c1_bit(&mut self) -> Tl4IntEnI2c1BitW<'_, Tl4IntEnSpec> {
        Tl4IntEnI2c1BitW::new(self, 2)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn tl4_int_en_irda_bit(&mut self) -> Tl4IntEnIrdaBitW<'_, Tl4IntEnSpec> {
        Tl4IntEnIrdaBitW::new(self, 3)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn tl4_int_en_i2s_pcm_bit(&mut self) -> Tl4IntEnI2sPcmBitW<'_, Tl4IntEnSpec> {
        Tl4IntEnI2sPcmBitW::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn tl4_int_en_i2c2_bit(&mut self) -> Tl4IntEnI2c2BitW<'_, Tl4IntEnSpec> {
        Tl4IntEnI2c2BitW::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn tl4_int_en_spi_bit(&mut self) -> Tl4IntEnSpiBitW<'_, Tl4IntEnSpec> {
        Tl4IntEnSpiBitW::new(self, 6)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn tl4_int_en_gpio_bit(&mut self) -> Tl4IntEnGpioBitW<'_, Tl4IntEnSpec> {
        Tl4IntEnGpioBitW::new(self, 7)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn tl4_int_en_reserve0_bit(&mut self) -> Tl4IntEnReserve0BitW<'_, Tl4IntEnSpec> {
        Tl4IntEnReserve0BitW::new(self, 8)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn tl4_int_en_pwm_bit(&mut self) -> Tl4IntEnPwmBitW<'_, Tl4IntEnSpec> {
        Tl4IntEnPwmBitW::new(self, 9)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn tl4_int_en_audio_bit(&mut self) -> Tl4IntEnAudioBitW<'_, Tl4IntEnSpec> {
        Tl4IntEnAudioBitW::new(self, 10)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn tl4_int_en_saradc_bit(&mut self) -> Tl4IntEnSaradcBitW<'_, Tl4IntEnSpec> {
        Tl4IntEnSaradcBitW::new(self, 11)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn tl4_int_en_sdio_bit(&mut self) -> Tl4IntEnSdioBitW<'_, Tl4IntEnSpec> {
        Tl4IntEnSdioBitW::new(self, 12)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn tl4_int_en_usb_bit(&mut self) -> Tl4IntEnUsbBitW<'_, Tl4IntEnSpec> {
        Tl4IntEnUsbBitW::new(self, 13)
    }
    #[doc = "Bit 14"]
    #[inline(always)]
    pub fn tl4_int_en_fft_bit(&mut self) -> Tl4IntEnFftBitW<'_, Tl4IntEnSpec> {
        Tl4IntEnFftBitW::new(self, 14)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn tl4_int_en_reserve1_bit(&mut self) -> Tl4IntEnReserve1BitW<'_, Tl4IntEnSpec> {
        Tl4IntEnReserve1BitW::new(self, 15)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn tl4_int_en_mailbox0_bit(&mut self) -> Tl4IntEnMailbox0BitW<'_, Tl4IntEnSpec> {
        Tl4IntEnMailbox0BitW::new(self, 16)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn tl4_int_en_mailbox1_bit(&mut self) -> Tl4IntEnMailbox1BitW<'_, Tl4IntEnSpec> {
        Tl4IntEnMailbox1BitW::new(self, 17)
    }
}
#[doc = "tl4_int_en register\n\nYou can [`read`](crate::Reg::read) this register and get [`tl4_int_en::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tl4_int_en::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Tl4IntEnSpec;
impl crate::RegisterSpec for Tl4IntEnSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`tl4_int_en::R`](R) reader structure"]
impl crate::Readable for Tl4IntEnSpec {}
#[doc = "`write(|w| ..)` method takes [`tl4_int_en::W`](W) writer structure"]
impl crate::Writable for Tl4IntEnSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets tl4_int_en to value 0"]
impl crate::Resettable for Tl4IntEnSpec {}
