#[doc = "Register `ctl1` reader"]
pub type R = crate::R<Ctl1Spec>;
#[doc = "Register `ctl1` writer"]
pub type W = crate::W<Ctl1Spec>;
#[doc = "Field `adcon` reader - < ADC converter on"]
pub type AdconR = crate::BitReader;
#[doc = "Field `adcon` writer - < ADC converter on"]
pub type AdconW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ctn` reader - < continuous conversion"]
pub type CtnR = crate::BitReader;
#[doc = "Field `ctn` writer - < continuous conversion"]
pub type CtnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `dma` reader - < direct memory access mode"]
pub type DmaR = crate::BitReader;
#[doc = "Field `dma` writer - < direct memory access mode"]
pub type DmaW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ddm` reader - < DMA disable mode"]
pub type DdmR = crate::BitReader;
#[doc = "Field `ddm` writer - < DMA disable mode"]
pub type DdmW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `eocm` reader - < end of conversion mode"]
pub type EocmR = crate::BitReader;
#[doc = "Field `eocm` writer - < end of conversion mode"]
pub type EocmW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `dal` reader - < data alignment"]
pub type DalR = crate::BitReader;
#[doc = "Field `dal` writer - < data alignment"]
pub type DalW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `etsic` reader - < external event select for inserted group"]
pub type EtsicR = crate::FieldReader;
#[doc = "Field `etsic` writer - < external event select for inserted group"]
pub type EtsicW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `etmic` reader - < external trigger conversion mode for inserted channels"]
pub type EtmicR = crate::FieldReader;
#[doc = "Field `etmic` writer - < external trigger conversion mode for inserted channels"]
pub type EtmicW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `swicst` reader - < start conversion of inserted channels"]
pub type SwicstR = crate::BitReader;
#[doc = "Field `swicst` writer - < start conversion of inserted channels"]
pub type SwicstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `etsrc` reader - < external event select for routine group"]
pub type EtsrcR = crate::FieldReader;
#[doc = "Field `etsrc` writer - < external event select for routine group"]
pub type EtsrcW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `etmrc` reader - < external trigger conversion mode for routine channels"]
pub type EtmrcR = crate::FieldReader;
#[doc = "Field `etmrc` writer - < external trigger conversion mode for routine channels"]
pub type EtmrcW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `swrcst` reader - < start conversion of routine channels"]
pub type SwrcstR = crate::BitReader;
#[doc = "Field `swrcst` writer - < start conversion of routine channels"]
pub type SwrcstW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - < ADC converter on"]
    #[inline(always)]
    pub fn adcon(&self) -> AdconR {
        AdconR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - < continuous conversion"]
    #[inline(always)]
    pub fn ctn(&self) -> CtnR {
        CtnR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 8 - < direct memory access mode"]
    #[inline(always)]
    pub fn dma(&self) -> DmaR {
        DmaR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - < DMA disable mode"]
    #[inline(always)]
    pub fn ddm(&self) -> DdmR {
        DdmR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - < end of conversion mode"]
    #[inline(always)]
    pub fn eocm(&self) -> EocmR {
        EocmR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - < data alignment"]
    #[inline(always)]
    pub fn dal(&self) -> DalR {
        DalR::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bits 16:19 - < external event select for inserted group"]
    #[inline(always)]
    pub fn etsic(&self) -> EtsicR {
        EtsicR::new(((self.bits >> 16) & 0x0f) as u8)
    }
    #[doc = "Bits 20:21 - < external trigger conversion mode for inserted channels"]
    #[inline(always)]
    pub fn etmic(&self) -> EtmicR {
        EtmicR::new(((self.bits >> 20) & 3) as u8)
    }
    #[doc = "Bit 22 - < start conversion of inserted channels"]
    #[inline(always)]
    pub fn swicst(&self) -> SwicstR {
        SwicstR::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bits 24:27 - < external event select for routine group"]
    #[inline(always)]
    pub fn etsrc(&self) -> EtsrcR {
        EtsrcR::new(((self.bits >> 24) & 0x0f) as u8)
    }
    #[doc = "Bits 28:29 - < external trigger conversion mode for routine channels"]
    #[inline(always)]
    pub fn etmrc(&self) -> EtmrcR {
        EtmrcR::new(((self.bits >> 28) & 3) as u8)
    }
    #[doc = "Bit 30 - < start conversion of routine channels"]
    #[inline(always)]
    pub fn swrcst(&self) -> SwrcstR {
        SwrcstR::new(((self.bits >> 30) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - < ADC converter on"]
    #[inline(always)]
    pub fn adcon(&mut self) -> AdconW<'_, Ctl1Spec> {
        AdconW::new(self, 0)
    }
    #[doc = "Bit 1 - < continuous conversion"]
    #[inline(always)]
    pub fn ctn(&mut self) -> CtnW<'_, Ctl1Spec> {
        CtnW::new(self, 1)
    }
    #[doc = "Bit 8 - < direct memory access mode"]
    #[inline(always)]
    pub fn dma(&mut self) -> DmaW<'_, Ctl1Spec> {
        DmaW::new(self, 8)
    }
    #[doc = "Bit 9 - < DMA disable mode"]
    #[inline(always)]
    pub fn ddm(&mut self) -> DdmW<'_, Ctl1Spec> {
        DdmW::new(self, 9)
    }
    #[doc = "Bit 10 - < end of conversion mode"]
    #[inline(always)]
    pub fn eocm(&mut self) -> EocmW<'_, Ctl1Spec> {
        EocmW::new(self, 10)
    }
    #[doc = "Bit 11 - < data alignment"]
    #[inline(always)]
    pub fn dal(&mut self) -> DalW<'_, Ctl1Spec> {
        DalW::new(self, 11)
    }
    #[doc = "Bits 16:19 - < external event select for inserted group"]
    #[inline(always)]
    pub fn etsic(&mut self) -> EtsicW<'_, Ctl1Spec> {
        EtsicW::new(self, 16)
    }
    #[doc = "Bits 20:21 - < external trigger conversion mode for inserted channels"]
    #[inline(always)]
    pub fn etmic(&mut self) -> EtmicW<'_, Ctl1Spec> {
        EtmicW::new(self, 20)
    }
    #[doc = "Bit 22 - < start conversion of inserted channels"]
    #[inline(always)]
    pub fn swicst(&mut self) -> SwicstW<'_, Ctl1Spec> {
        SwicstW::new(self, 22)
    }
    #[doc = "Bits 24:27 - < external event select for routine group"]
    #[inline(always)]
    pub fn etsrc(&mut self) -> EtsrcW<'_, Ctl1Spec> {
        EtsrcW::new(self, 24)
    }
    #[doc = "Bits 28:29 - < external trigger conversion mode for routine channels"]
    #[inline(always)]
    pub fn etmrc(&mut self) -> EtmrcW<'_, Ctl1Spec> {
        EtmrcW::new(self, 28)
    }
    #[doc = "Bit 30 - < start conversion of routine channels"]
    #[inline(always)]
    pub fn swrcst(&mut self) -> SwrcstW<'_, Ctl1Spec> {
        SwrcstW::new(self, 30)
    }
}
#[doc = "< ADC control register 1\n\nYou can [`read`](crate::Reg::read) this register and get [`ctl1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctl1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ctl1Spec;
impl crate::RegisterSpec for Ctl1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ctl1::R`](R) reader structure"]
impl crate::Readable for Ctl1Spec {}
#[doc = "`write(|w| ..)` method takes [`ctl1::W`](W) writer structure"]
impl crate::Writable for Ctl1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ctl1 to value 0"]
impl crate::Resettable for Ctl1Spec {}
