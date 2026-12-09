#[doc = "Register `config` reader"]
pub type R = crate::R<ConfigSpec>;
#[doc = "Register `config` writer"]
pub type W = crate::W<ConfigSpec>;
#[doc = "Field `spi_cr_spi_m_en` reader - "]
pub type SpiCrSpiMEnR = crate::BitReader;
#[doc = "Field `spi_cr_spi_m_en` writer - "]
pub type SpiCrSpiMEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `spi_cr_spi_s_en` reader - "]
pub type SpiCrSpiSEnR = crate::BitReader;
#[doc = "Field `spi_cr_spi_s_en` writer - "]
pub type SpiCrSpiSEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `spi_cr_spi_frame_size` reader - "]
pub type SpiCrSpiFrameSizeR = crate::FieldReader;
#[doc = "Field `spi_cr_spi_frame_size` writer - "]
pub type SpiCrSpiFrameSizeW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `spi_cr_spi_sclk_pol` reader - "]
pub type SpiCrSpiSclkPolR = crate::BitReader;
#[doc = "Field `spi_cr_spi_sclk_pol` writer - "]
pub type SpiCrSpiSclkPolW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `spi_cr_spi_sclk_ph` reader - "]
pub type SpiCrSpiSclkPhR = crate::BitReader;
#[doc = "Field `spi_cr_spi_sclk_ph` writer - "]
pub type SpiCrSpiSclkPhW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `spi_cr_spi_bit_inv` reader - "]
pub type SpiCrSpiBitInvR = crate::BitReader;
#[doc = "Field `spi_cr_spi_bit_inv` writer - "]
pub type SpiCrSpiBitInvW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `spi_cr_spi_byte_inv` reader - "]
pub type SpiCrSpiByteInvR = crate::BitReader;
#[doc = "Field `spi_cr_spi_byte_inv` writer - "]
pub type SpiCrSpiByteInvW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `spi_cr_spi_rxd_ignr_en` reader - "]
pub type SpiCrSpiRxdIgnrEnR = crate::BitReader;
#[doc = "Field `spi_cr_spi_rxd_ignr_en` writer - "]
pub type SpiCrSpiRxdIgnrEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `spi_cr_spi_m_cont_en` reader - "]
pub type SpiCrSpiMContEnR = crate::BitReader;
#[doc = "Field `spi_cr_spi_m_cont_en` writer - "]
pub type SpiCrSpiMContEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `spi_cr_spi_s_3pin_mode` reader - "]
pub type SpiCrSpiS3pinModeR = crate::BitReader;
#[doc = "Field `spi_cr_spi_s_3pin_mode` writer - "]
pub type SpiCrSpiS3pinModeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `spi_cr_spi_deg_en` reader - "]
pub type SpiCrSpiDegEnR = crate::BitReader;
#[doc = "Field `spi_cr_spi_deg_en` writer - "]
pub type SpiCrSpiDegEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `spi_cr_spi_deg_cnt` reader - "]
pub type SpiCrSpiDegCntR = crate::FieldReader;
#[doc = "Field `spi_cr_spi_deg_cnt` writer - "]
pub type SpiCrSpiDegCntW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn spi_cr_spi_m_en(&self) -> SpiCrSpiMEnR {
        SpiCrSpiMEnR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn spi_cr_spi_s_en(&self) -> SpiCrSpiSEnR {
        SpiCrSpiSEnR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn spi_cr_spi_frame_size(&self) -> SpiCrSpiFrameSizeR {
        SpiCrSpiFrameSizeR::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn spi_cr_spi_sclk_pol(&self) -> SpiCrSpiSclkPolR {
        SpiCrSpiSclkPolR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn spi_cr_spi_sclk_ph(&self) -> SpiCrSpiSclkPhR {
        SpiCrSpiSclkPhR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn spi_cr_spi_bit_inv(&self) -> SpiCrSpiBitInvR {
        SpiCrSpiBitInvR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn spi_cr_spi_byte_inv(&self) -> SpiCrSpiByteInvR {
        SpiCrSpiByteInvR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn spi_cr_spi_rxd_ignr_en(&self) -> SpiCrSpiRxdIgnrEnR {
        SpiCrSpiRxdIgnrEnR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn spi_cr_spi_m_cont_en(&self) -> SpiCrSpiMContEnR {
        SpiCrSpiMContEnR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn spi_cr_spi_s_3pin_mode(&self) -> SpiCrSpiS3pinModeR {
        SpiCrSpiS3pinModeR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn spi_cr_spi_deg_en(&self) -> SpiCrSpiDegEnR {
        SpiCrSpiDegEnR::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bits 12:15"]
    #[inline(always)]
    pub fn spi_cr_spi_deg_cnt(&self) -> SpiCrSpiDegCntR {
        SpiCrSpiDegCntR::new(((self.bits >> 12) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn spi_cr_spi_m_en(&mut self) -> SpiCrSpiMEnW<'_, ConfigSpec> {
        SpiCrSpiMEnW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn spi_cr_spi_s_en(&mut self) -> SpiCrSpiSEnW<'_, ConfigSpec> {
        SpiCrSpiSEnW::new(self, 1)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn spi_cr_spi_frame_size(&mut self) -> SpiCrSpiFrameSizeW<'_, ConfigSpec> {
        SpiCrSpiFrameSizeW::new(self, 2)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn spi_cr_spi_sclk_pol(&mut self) -> SpiCrSpiSclkPolW<'_, ConfigSpec> {
        SpiCrSpiSclkPolW::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn spi_cr_spi_sclk_ph(&mut self) -> SpiCrSpiSclkPhW<'_, ConfigSpec> {
        SpiCrSpiSclkPhW::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn spi_cr_spi_bit_inv(&mut self) -> SpiCrSpiBitInvW<'_, ConfigSpec> {
        SpiCrSpiBitInvW::new(self, 6)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn spi_cr_spi_byte_inv(&mut self) -> SpiCrSpiByteInvW<'_, ConfigSpec> {
        SpiCrSpiByteInvW::new(self, 7)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn spi_cr_spi_rxd_ignr_en(&mut self) -> SpiCrSpiRxdIgnrEnW<'_, ConfigSpec> {
        SpiCrSpiRxdIgnrEnW::new(self, 8)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn spi_cr_spi_m_cont_en(&mut self) -> SpiCrSpiMContEnW<'_, ConfigSpec> {
        SpiCrSpiMContEnW::new(self, 9)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn spi_cr_spi_s_3pin_mode(&mut self) -> SpiCrSpiS3pinModeW<'_, ConfigSpec> {
        SpiCrSpiS3pinModeW::new(self, 10)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn spi_cr_spi_deg_en(&mut self) -> SpiCrSpiDegEnW<'_, ConfigSpec> {
        SpiCrSpiDegEnW::new(self, 11)
    }
    #[doc = "Bits 12:15"]
    #[inline(always)]
    pub fn spi_cr_spi_deg_cnt(&mut self) -> SpiCrSpiDegCntW<'_, ConfigSpec> {
        SpiCrSpiDegCntW::new(self, 12)
    }
}
#[doc = "Function configuration register\n\nYou can [`read`](crate::Reg::read) this register and get [`config::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`config::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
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
