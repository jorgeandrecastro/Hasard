#[doc = "Register `ctl` reader"]
pub type R = crate::R<CtlSpec>;
#[doc = "Register `ctl` writer"]
pub type W = crate::W<CtlSpec>;
#[doc = "Field `caudir` reader - < algorithm direction"]
pub type CaudirR = crate::BitReader;
#[doc = "Field `caudir` writer - < algorithm direction"]
pub type CaudirW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `datam` reader - < data swapping selection"]
pub type DatamR = crate::FieldReader;
#[doc = "Field `datam` writer - < data swapping selection"]
pub type DatamW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `keym` reader - < key length selection when aes mode"]
pub type KeymR = crate::FieldReader;
#[doc = "Field `keym` writer - < key length selection when aes mode"]
pub type KeymW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `fflush` reader - < FIFO flush"]
pub type FflushR = crate::BitReader;
#[doc = "Field `fflush` writer - < FIFO flush"]
pub type FflushW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `cauen` reader - < cryptographic module enable"]
pub type CauenR = crate::BitReader;
#[doc = "Field `cauen` writer - < cryptographic module enable"]
pub type CauenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `gcm_ccmph` reader - < GCM CCM phase"]
pub type GcmCcmphR = crate::FieldReader;
#[doc = "Field `gcm_ccmph` writer - < GCM CCM phase"]
pub type GcmCcmphW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `nbpilb` reader - < number of bytes padding in last block"]
pub type NbpilbR = crate::FieldReader;
#[doc = "Field `nbpilb` writer - < number of bytes padding in last block"]
pub type NbpilbW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
impl R {
    #[doc = "Bit 2 - < algorithm direction"]
    #[inline(always)]
    pub fn caudir(&self) -> CaudirR {
        CaudirR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bits 6:7 - < data swapping selection"]
    #[inline(always)]
    pub fn datam(&self) -> DatamR {
        DatamR::new(((self.bits >> 6) & 3) as u8)
    }
    #[doc = "Bits 8:9 - < key length selection when aes mode"]
    #[inline(always)]
    pub fn keym(&self) -> KeymR {
        KeymR::new(((self.bits >> 8) & 3) as u8)
    }
    #[doc = "Bit 14 - < FIFO flush"]
    #[inline(always)]
    pub fn fflush(&self) -> FflushR {
        FflushR::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - < cryptographic module enable"]
    #[inline(always)]
    pub fn cauen(&self) -> CauenR {
        CauenR::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bits 16:17 - < GCM CCM phase"]
    #[inline(always)]
    pub fn gcm_ccmph(&self) -> GcmCcmphR {
        GcmCcmphR::new(((self.bits >> 16) & 3) as u8)
    }
    #[doc = "Bits 20:23 - < number of bytes padding in last block"]
    #[inline(always)]
    pub fn nbpilb(&self) -> NbpilbR {
        NbpilbR::new(((self.bits >> 20) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Bit 2 - < algorithm direction"]
    #[inline(always)]
    pub fn caudir(&mut self) -> CaudirW<'_, CtlSpec> {
        CaudirW::new(self, 2)
    }
    #[doc = "Bits 6:7 - < data swapping selection"]
    #[inline(always)]
    pub fn datam(&mut self) -> DatamW<'_, CtlSpec> {
        DatamW::new(self, 6)
    }
    #[doc = "Bits 8:9 - < key length selection when aes mode"]
    #[inline(always)]
    pub fn keym(&mut self) -> KeymW<'_, CtlSpec> {
        KeymW::new(self, 8)
    }
    #[doc = "Bit 14 - < FIFO flush"]
    #[inline(always)]
    pub fn fflush(&mut self) -> FflushW<'_, CtlSpec> {
        FflushW::new(self, 14)
    }
    #[doc = "Bit 15 - < cryptographic module enable"]
    #[inline(always)]
    pub fn cauen(&mut self) -> CauenW<'_, CtlSpec> {
        CauenW::new(self, 15)
    }
    #[doc = "Bits 16:17 - < GCM CCM phase"]
    #[inline(always)]
    pub fn gcm_ccmph(&mut self) -> GcmCcmphW<'_, CtlSpec> {
        GcmCcmphW::new(self, 16)
    }
    #[doc = "Bits 20:23 - < number of bytes padding in last block"]
    #[inline(always)]
    pub fn nbpilb(&mut self) -> NbpilbW<'_, CtlSpec> {
        NbpilbW::new(self, 20)
    }
}
#[doc = "< control register\n\nYou can [`read`](crate::Reg::read) this register and get [`ctl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CtlSpec;
impl crate::RegisterSpec for CtlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ctl::R`](R) reader structure"]
impl crate::Readable for CtlSpec {}
#[doc = "`write(|w| ..)` method takes [`ctl::W`](W) writer structure"]
impl crate::Writable for CtlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ctl to value 0"]
impl crate::Resettable for CtlSpec {}
