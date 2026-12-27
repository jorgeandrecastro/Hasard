#[doc = "Register `ctrl` reader"]
pub type R = crate::R<CtrlSpec>;
#[doc = "Register `ctrl` writer"]
pub type W = crate::W<CtrlSpec>;
#[doc = "Field `txint_mode` reader - "]
pub type TxintModeR = crate::FieldReader;
#[doc = "Field `txint_mode` writer - "]
pub type TxintModeW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `rxint_mode` reader - "]
pub type RxintModeR = crate::FieldReader;
#[doc = "Field `rxint_mode` writer - "]
pub type RxintModeW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `txovr_en` reader - "]
pub type TxovrEnR = crate::BitReader;
#[doc = "Field `txovr_en` writer - "]
pub type TxovrEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `rxovr_en` reader - "]
pub type RxovrEnR = crate::BitReader;
#[doc = "Field `rxovr_en` writer - "]
pub type RxovrEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `txint_en` reader - "]
pub type TxintEnR = crate::BitReader;
#[doc = "Field `txint_en` writer - "]
pub type TxintEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `rxint_en` reader - "]
pub type RxintEnR = crate::BitReader;
#[doc = "Field `rxint_en` writer - "]
pub type RxintEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `spi_ckr` reader - "]
pub type SpiCkrR = crate::FieldReader;
#[doc = "Field `spi_ckr` writer - "]
pub type SpiCkrW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `spi_s_cs_up_int_en` reader - "]
pub type SpiSCsUpIntEnR = crate::BitReader;
#[doc = "Field `spi_s_cs_up_int_en` writer - "]
pub type SpiSCsUpIntEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ctrl_nssmd_3` reader - "]
pub type CtrlNssmd3R = crate::BitReader;
#[doc = "Field `ctrl_nssmd_3` writer - "]
pub type CtrlNssmd3W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `bit_wdth` reader - "]
pub type BitWdthR = crate::BitReader;
#[doc = "Field `bit_wdth` writer - "]
pub type BitWdthW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `lsb_first` reader - "]
pub type LsbFirstR = crate::BitReader;
#[doc = "Field `lsb_first` writer - "]
pub type LsbFirstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ckpol` reader - "]
pub type CkpolR = crate::BitReader;
#[doc = "Field `ckpol` writer - "]
pub type CkpolW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ckpha` reader - "]
pub type CkphaR = crate::BitReader;
#[doc = "Field `ckpha` writer - "]
pub type CkphaW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `msten` reader - "]
pub type MstenR = crate::BitReader;
#[doc = "Field `msten` writer - "]
pub type MstenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `spien` reader - "]
pub type SpienR = crate::BitReader;
#[doc = "Field `spien` writer - "]
pub type SpienW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:1"]
    #[inline(always)]
    pub fn txint_mode(&self) -> TxintModeR {
        TxintModeR::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn rxint_mode(&self) -> RxintModeR {
        RxintModeR::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn txovr_en(&self) -> TxovrEnR {
        TxovrEnR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn rxovr_en(&self) -> RxovrEnR {
        RxovrEnR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn txint_en(&self) -> TxintEnR {
        TxintEnR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn rxint_en(&self) -> RxintEnR {
        RxintEnR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bits 8:15"]
    #[inline(always)]
    pub fn spi_ckr(&self) -> SpiCkrR {
        SpiCkrR::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn spi_s_cs_up_int_en(&self) -> SpiSCsUpIntEnR {
        SpiSCsUpIntEnR::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn ctrl_nssmd_3(&self) -> CtrlNssmd3R {
        CtrlNssmd3R::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18"]
    #[inline(always)]
    pub fn bit_wdth(&self) -> BitWdthR {
        BitWdthR::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19"]
    #[inline(always)]
    pub fn lsb_first(&self) -> LsbFirstR {
        LsbFirstR::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn ckpol(&self) -> CkpolR {
        CkpolR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn ckpha(&self) -> CkphaR {
        CkphaR::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn msten(&self) -> MstenR {
        MstenR::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23"]
    #[inline(always)]
    pub fn spien(&self) -> SpienR {
        SpienR::new(((self.bits >> 23) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:1"]
    #[inline(always)]
    pub fn txint_mode(&mut self) -> TxintModeW<'_, CtrlSpec> {
        TxintModeW::new(self, 0)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn rxint_mode(&mut self) -> RxintModeW<'_, CtrlSpec> {
        RxintModeW::new(self, 2)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn txovr_en(&mut self) -> TxovrEnW<'_, CtrlSpec> {
        TxovrEnW::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn rxovr_en(&mut self) -> RxovrEnW<'_, CtrlSpec> {
        RxovrEnW::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn txint_en(&mut self) -> TxintEnW<'_, CtrlSpec> {
        TxintEnW::new(self, 6)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn rxint_en(&mut self) -> RxintEnW<'_, CtrlSpec> {
        RxintEnW::new(self, 7)
    }
    #[doc = "Bits 8:15"]
    #[inline(always)]
    pub fn spi_ckr(&mut self) -> SpiCkrW<'_, CtrlSpec> {
        SpiCkrW::new(self, 8)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn spi_s_cs_up_int_en(&mut self) -> SpiSCsUpIntEnW<'_, CtrlSpec> {
        SpiSCsUpIntEnW::new(self, 16)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn ctrl_nssmd_3(&mut self) -> CtrlNssmd3W<'_, CtrlSpec> {
        CtrlNssmd3W::new(self, 17)
    }
    #[doc = "Bit 18"]
    #[inline(always)]
    pub fn bit_wdth(&mut self) -> BitWdthW<'_, CtrlSpec> {
        BitWdthW::new(self, 18)
    }
    #[doc = "Bit 19"]
    #[inline(always)]
    pub fn lsb_first(&mut self) -> LsbFirstW<'_, CtrlSpec> {
        LsbFirstW::new(self, 19)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn ckpol(&mut self) -> CkpolW<'_, CtrlSpec> {
        CkpolW::new(self, 20)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn ckpha(&mut self) -> CkphaW<'_, CtrlSpec> {
        CkphaW::new(self, 21)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn msten(&mut self) -> MstenW<'_, CtrlSpec> {
        MstenW::new(self, 22)
    }
    #[doc = "Bit 23"]
    #[inline(always)]
    pub fn spien(&mut self) -> SpienW<'_, CtrlSpec> {
        SpienW::new(self, 23)
    }
}
#[doc = "ctrl register\n\nYou can [`read`](crate::Reg::read) this register and get [`ctrl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctrl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CtrlSpec;
impl crate::RegisterSpec for CtrlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ctrl::R`](R) reader structure"]
impl crate::Readable for CtrlSpec {}
#[doc = "`write(|w| ..)` method takes [`ctrl::W`](W) writer structure"]
impl crate::Writable for CtrlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ctrl to value 0"]
impl crate::Resettable for CtrlSpec {}
