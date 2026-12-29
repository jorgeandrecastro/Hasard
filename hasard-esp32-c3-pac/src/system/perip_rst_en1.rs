#[doc = "Register `PERIP_RST_EN1` reader"]
pub type R = crate::R<PeripRstEn1Spec>;
#[doc = "Register `PERIP_RST_EN1` writer"]
pub type W = crate::W<PeripRstEn1Spec>;
#[doc = "Field `CRYPTO_AES_RST` reader - reg_crypto_aes_rst"]
pub type CryptoAesRstR = crate::BitReader;
#[doc = "Field `CRYPTO_AES_RST` writer - reg_crypto_aes_rst"]
pub type CryptoAesRstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CRYPTO_SHA_RST` reader - reg_crypto_sha_rst"]
pub type CryptoShaRstR = crate::BitReader;
#[doc = "Field `CRYPTO_SHA_RST` writer - reg_crypto_sha_rst"]
pub type CryptoShaRstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CRYPTO_RSA_RST` reader - reg_crypto_rsa_rst"]
pub type CryptoRsaRstR = crate::BitReader;
#[doc = "Field `CRYPTO_RSA_RST` writer - reg_crypto_rsa_rst"]
pub type CryptoRsaRstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CRYPTO_DS_RST` reader - reg_crypto_ds_rst"]
pub type CryptoDsRstR = crate::BitReader;
#[doc = "Field `CRYPTO_DS_RST` writer - reg_crypto_ds_rst"]
pub type CryptoDsRstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CRYPTO_HMAC_RST` reader - reg_crypto_hmac_rst"]
pub type CryptoHmacRstR = crate::BitReader;
#[doc = "Field `CRYPTO_HMAC_RST` writer - reg_crypto_hmac_rst"]
pub type CryptoHmacRstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `DMA_RST` reader - reg_dma_rst"]
pub type DmaRstR = crate::BitReader;
#[doc = "Field `DMA_RST` writer - reg_dma_rst"]
pub type DmaRstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SDIO_HOST_RST` reader - reg_sdio_host_rst"]
pub type SdioHostRstR = crate::BitReader;
#[doc = "Field `SDIO_HOST_RST` writer - reg_sdio_host_rst"]
pub type SdioHostRstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `LCD_CAM_RST` reader - reg_lcd_cam_rst"]
pub type LcdCamRstR = crate::BitReader;
#[doc = "Field `LCD_CAM_RST` writer - reg_lcd_cam_rst"]
pub type LcdCamRstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `UART2_RST` reader - reg_uart2_rst"]
pub type Uart2RstR = crate::BitReader;
#[doc = "Field `UART2_RST` writer - reg_uart2_rst"]
pub type Uart2RstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `TSENS_RST` reader - reg_tsens_rst"]
pub type TsensRstR = crate::BitReader;
#[doc = "Field `TSENS_RST` writer - reg_tsens_rst"]
pub type TsensRstW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 1 - reg_crypto_aes_rst"]
    #[inline(always)]
    pub fn crypto_aes_rst(&self) -> CryptoAesRstR {
        CryptoAesRstR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - reg_crypto_sha_rst"]
    #[inline(always)]
    pub fn crypto_sha_rst(&self) -> CryptoShaRstR {
        CryptoShaRstR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - reg_crypto_rsa_rst"]
    #[inline(always)]
    pub fn crypto_rsa_rst(&self) -> CryptoRsaRstR {
        CryptoRsaRstR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - reg_crypto_ds_rst"]
    #[inline(always)]
    pub fn crypto_ds_rst(&self) -> CryptoDsRstR {
        CryptoDsRstR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - reg_crypto_hmac_rst"]
    #[inline(always)]
    pub fn crypto_hmac_rst(&self) -> CryptoHmacRstR {
        CryptoHmacRstR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - reg_dma_rst"]
    #[inline(always)]
    pub fn dma_rst(&self) -> DmaRstR {
        DmaRstR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - reg_sdio_host_rst"]
    #[inline(always)]
    pub fn sdio_host_rst(&self) -> SdioHostRstR {
        SdioHostRstR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - reg_lcd_cam_rst"]
    #[inline(always)]
    pub fn lcd_cam_rst(&self) -> LcdCamRstR {
        LcdCamRstR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - reg_uart2_rst"]
    #[inline(always)]
    pub fn uart2_rst(&self) -> Uart2RstR {
        Uart2RstR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - reg_tsens_rst"]
    #[inline(always)]
    pub fn tsens_rst(&self) -> TsensRstR {
        TsensRstR::new(((self.bits >> 10) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 1 - reg_crypto_aes_rst"]
    #[inline(always)]
    pub fn crypto_aes_rst(&mut self) -> CryptoAesRstW<'_, PeripRstEn1Spec> {
        CryptoAesRstW::new(self, 1)
    }
    #[doc = "Bit 2 - reg_crypto_sha_rst"]
    #[inline(always)]
    pub fn crypto_sha_rst(&mut self) -> CryptoShaRstW<'_, PeripRstEn1Spec> {
        CryptoShaRstW::new(self, 2)
    }
    #[doc = "Bit 3 - reg_crypto_rsa_rst"]
    #[inline(always)]
    pub fn crypto_rsa_rst(&mut self) -> CryptoRsaRstW<'_, PeripRstEn1Spec> {
        CryptoRsaRstW::new(self, 3)
    }
    #[doc = "Bit 4 - reg_crypto_ds_rst"]
    #[inline(always)]
    pub fn crypto_ds_rst(&mut self) -> CryptoDsRstW<'_, PeripRstEn1Spec> {
        CryptoDsRstW::new(self, 4)
    }
    #[doc = "Bit 5 - reg_crypto_hmac_rst"]
    #[inline(always)]
    pub fn crypto_hmac_rst(&mut self) -> CryptoHmacRstW<'_, PeripRstEn1Spec> {
        CryptoHmacRstW::new(self, 5)
    }
    #[doc = "Bit 6 - reg_dma_rst"]
    #[inline(always)]
    pub fn dma_rst(&mut self) -> DmaRstW<'_, PeripRstEn1Spec> {
        DmaRstW::new(self, 6)
    }
    #[doc = "Bit 7 - reg_sdio_host_rst"]
    #[inline(always)]
    pub fn sdio_host_rst(&mut self) -> SdioHostRstW<'_, PeripRstEn1Spec> {
        SdioHostRstW::new(self, 7)
    }
    #[doc = "Bit 8 - reg_lcd_cam_rst"]
    #[inline(always)]
    pub fn lcd_cam_rst(&mut self) -> LcdCamRstW<'_, PeripRstEn1Spec> {
        LcdCamRstW::new(self, 8)
    }
    #[doc = "Bit 9 - reg_uart2_rst"]
    #[inline(always)]
    pub fn uart2_rst(&mut self) -> Uart2RstW<'_, PeripRstEn1Spec> {
        Uart2RstW::new(self, 9)
    }
    #[doc = "Bit 10 - reg_tsens_rst"]
    #[inline(always)]
    pub fn tsens_rst(&mut self) -> TsensRstW<'_, PeripRstEn1Spec> {
        TsensRstW::new(self, 10)
    }
}
#[doc = "peripheral reset register\n\nYou can [`read`](crate::Reg::read) this register and get [`perip_rst_en1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`perip_rst_en1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PeripRstEn1Spec;
impl crate::RegisterSpec for PeripRstEn1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`perip_rst_en1::R`](R) reader structure"]
impl crate::Readable for PeripRstEn1Spec {}
#[doc = "`write(|w| ..)` method takes [`perip_rst_en1::W`](W) writer structure"]
impl crate::Writable for PeripRstEn1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets PERIP_RST_EN1 to value 0x01fe"]
impl crate::Resettable for PeripRstEn1Spec {
    const RESET_VALUE: u32 = 0x01fe;
}
