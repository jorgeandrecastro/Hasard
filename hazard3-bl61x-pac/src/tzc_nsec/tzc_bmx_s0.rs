#[doc = "Register `tzc_bmx_s0` reader"]
pub type R = crate::R<TzcBmxS0Spec>;
#[doc = "Register `tzc_bmx_s0` writer"]
pub type W = crate::W<TzcBmxS0Spec>;
#[doc = "Field `tzc_bmx_dma_tzsid_en` reader - "]
pub type TzcBmxDmaTzsidEnR = crate::FieldReader;
#[doc = "Field `tzc_bmx_pwr_tzsid_en` reader - "]
pub type TzcBmxPwrTzsidEnR = crate::FieldReader;
#[doc = "Field `tzc_bmx_sdh_tzsid_en` reader - "]
pub type TzcBmxSdhTzsidEnR = crate::FieldReader;
#[doc = "Field `tzc_bmx_emac_tzsid_en` reader - "]
pub type TzcBmxEmacTzsidEnR = crate::FieldReader;
#[doc = "Field `tzc_bmx_sdu_tzsid_en` reader - "]
pub type TzcBmxSduTzsidEnR = crate::FieldReader;
#[doc = "Field `tzc_bmx_dma_tzsid_lock` reader - "]
pub type TzcBmxDmaTzsidLockR = crate::BitReader;
#[doc = "Field `tzc_bmx_pwr_tzsid_lock` reader - "]
pub type TzcBmxPwrTzsidLockR = crate::BitReader;
#[doc = "Field `tzc_bmx_sdh_tzsid_lock` reader - "]
pub type TzcBmxSdhTzsidLockR = crate::BitReader;
#[doc = "Field `tzc_bmx_emac_tzsid_lock` reader - "]
pub type TzcBmxEmacTzsidLockR = crate::BitReader;
#[doc = "Field `tzc_bmx_sdu_tzsid_lock` reader - "]
pub type TzcBmxSduTzsidLockR = crate::BitReader;
impl R {
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn tzc_bmx_dma_tzsid_en(&self) -> TzcBmxDmaTzsidEnR {
        TzcBmxDmaTzsidEnR::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bits 6:7"]
    #[inline(always)]
    pub fn tzc_bmx_pwr_tzsid_en(&self) -> TzcBmxPwrTzsidEnR {
        TzcBmxPwrTzsidEnR::new(((self.bits >> 6) & 3) as u8)
    }
    #[doc = "Bits 8:9"]
    #[inline(always)]
    pub fn tzc_bmx_sdh_tzsid_en(&self) -> TzcBmxSdhTzsidEnR {
        TzcBmxSdhTzsidEnR::new(((self.bits >> 8) & 3) as u8)
    }
    #[doc = "Bits 10:11"]
    #[inline(always)]
    pub fn tzc_bmx_emac_tzsid_en(&self) -> TzcBmxEmacTzsidEnR {
        TzcBmxEmacTzsidEnR::new(((self.bits >> 10) & 3) as u8)
    }
    #[doc = "Bits 12:13"]
    #[inline(always)]
    pub fn tzc_bmx_sdu_tzsid_en(&self) -> TzcBmxSduTzsidEnR {
        TzcBmxSduTzsidEnR::new(((self.bits >> 12) & 3) as u8)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn tzc_bmx_dma_tzsid_lock(&self) -> TzcBmxDmaTzsidLockR {
        TzcBmxDmaTzsidLockR::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 19"]
    #[inline(always)]
    pub fn tzc_bmx_pwr_tzsid_lock(&self) -> TzcBmxPwrTzsidLockR {
        TzcBmxPwrTzsidLockR::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn tzc_bmx_sdh_tzsid_lock(&self) -> TzcBmxSdhTzsidLockR {
        TzcBmxSdhTzsidLockR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn tzc_bmx_emac_tzsid_lock(&self) -> TzcBmxEmacTzsidLockR {
        TzcBmxEmacTzsidLockR::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn tzc_bmx_sdu_tzsid_lock(&self) -> TzcBmxSduTzsidLockR {
        TzcBmxSduTzsidLockR::new(((self.bits >> 22) & 1) != 0)
    }
}
impl W {}
#[doc = "tzc_bmx_s0 register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_bmx_s0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_bmx_s0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TzcBmxS0Spec;
impl crate::RegisterSpec for TzcBmxS0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`tzc_bmx_s0::R`](R) reader structure"]
impl crate::Readable for TzcBmxS0Spec {}
#[doc = "`write(|w| ..)` method takes [`tzc_bmx_s0::W`](W) writer structure"]
impl crate::Writable for TzcBmxS0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets tzc_bmx_s0 to value 0x3fcc"]
impl crate::Resettable for TzcBmxS0Spec {
    const RESET_VALUE: u32 = 0x3fcc;
}
