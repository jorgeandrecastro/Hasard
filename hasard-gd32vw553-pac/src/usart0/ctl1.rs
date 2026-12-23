#[doc = "Register `ctl1` reader"]
pub type R = crate::R<Ctl1Spec>;
#[doc = "Register `ctl1` writer"]
pub type W = crate::W<Ctl1Spec>;
#[doc = "Field `addm` reader - < address detection mode"]
pub type AddmR = crate::BitReader;
#[doc = "Field `addm` writer - < address detection mode"]
pub type AddmW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `lblen` reader - < LIN break frame length"]
pub type LblenR = crate::BitReader;
#[doc = "Field `lblen` writer - < LIN break frame length"]
pub type LblenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `lbdie` reader - < enable LIN break detection interrupt"]
pub type LbdieR = crate::BitReader;
#[doc = "Field `lbdie` writer - < enable LIN break detection interrupt"]
pub type LbdieW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `clen` reader - < last bit clock pulse"]
pub type ClenR = crate::BitReader;
#[doc = "Field `clen` writer - < last bit clock pulse"]
pub type ClenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `cph` reader - < clock phase"]
pub type CphR = crate::BitReader;
#[doc = "Field `cph` writer - < clock phase"]
pub type CphW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `cpl` reader - < clock polarity"]
pub type CplR = crate::BitReader;
#[doc = "Field `cpl` writer - < clock polarity"]
pub type CplW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `cken` reader - < enable ck pin"]
pub type CkenR = crate::BitReader;
#[doc = "Field `cken` writer - < enable ck pin"]
pub type CkenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `stb` reader - < stop bits length"]
pub type StbR = crate::FieldReader;
#[doc = "Field `stb` writer - < stop bits length"]
pub type StbW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `lmen` reader - < enable LIN mode"]
pub type LmenR = crate::BitReader;
#[doc = "Field `lmen` writer - < enable LIN mode"]
pub type LmenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `strp` reader - < swap TX/RX pins"]
pub type StrpR = crate::BitReader;
#[doc = "Field `strp` writer - < swap TX/RX pins"]
pub type StrpW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `rinv` reader - < RX pin level inversion"]
pub type RinvR = crate::BitReader;
#[doc = "Field `rinv` writer - < RX pin level inversion"]
pub type RinvW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tinv` reader - < TX pin level inversion"]
pub type TinvR = crate::BitReader;
#[doc = "Field `tinv` writer - < TX pin level inversion"]
pub type TinvW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `dinv` reader - < data bit level inversion"]
pub type DinvR = crate::BitReader;
#[doc = "Field `dinv` writer - < data bit level inversion"]
pub type DinvW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `msbf` reader - < most significant bit first"]
pub type MsbfR = crate::BitReader;
#[doc = "Field `msbf` writer - < most significant bit first"]
pub type MsbfW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `rten` reader - < enable receiver timeout"]
pub type RtenR = crate::BitReader;
#[doc = "Field `rten` writer - < enable receiver timeout"]
pub type RtenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `addr` reader - < address of the USART terminal"]
pub type AddrR = crate::FieldReader;
#[doc = "Field `addr` writer - < address of the USART terminal"]
pub type AddrW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
impl R {
    #[doc = "Bit 4 - < address detection mode"]
    #[inline(always)]
    pub fn addm(&self) -> AddmR {
        AddmR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - < LIN break frame length"]
    #[inline(always)]
    pub fn lblen(&self) -> LblenR {
        LblenR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - < enable LIN break detection interrupt"]
    #[inline(always)]
    pub fn lbdie(&self) -> LbdieR {
        LbdieR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 8 - < last bit clock pulse"]
    #[inline(always)]
    pub fn clen(&self) -> ClenR {
        ClenR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - < clock phase"]
    #[inline(always)]
    pub fn cph(&self) -> CphR {
        CphR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - < clock polarity"]
    #[inline(always)]
    pub fn cpl(&self) -> CplR {
        CplR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - < enable ck pin"]
    #[inline(always)]
    pub fn cken(&self) -> CkenR {
        CkenR::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bits 12:13 - < stop bits length"]
    #[inline(always)]
    pub fn stb(&self) -> StbR {
        StbR::new(((self.bits >> 12) & 3) as u8)
    }
    #[doc = "Bit 14 - < enable LIN mode"]
    #[inline(always)]
    pub fn lmen(&self) -> LmenR {
        LmenR::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - < swap TX/RX pins"]
    #[inline(always)]
    pub fn strp(&self) -> StrpR {
        StrpR::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - < RX pin level inversion"]
    #[inline(always)]
    pub fn rinv(&self) -> RinvR {
        RinvR::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - < TX pin level inversion"]
    #[inline(always)]
    pub fn tinv(&self) -> TinvR {
        TinvR::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - < data bit level inversion"]
    #[inline(always)]
    pub fn dinv(&self) -> DinvR {
        DinvR::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - < most significant bit first"]
    #[inline(always)]
    pub fn msbf(&self) -> MsbfR {
        MsbfR::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 23 - < enable receiver timeout"]
    #[inline(always)]
    pub fn rten(&self) -> RtenR {
        RtenR::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bits 24:31 - < address of the USART terminal"]
    #[inline(always)]
    pub fn addr(&self) -> AddrR {
        AddrR::new(((self.bits >> 24) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bit 4 - < address detection mode"]
    #[inline(always)]
    pub fn addm(&mut self) -> AddmW<'_, Ctl1Spec> {
        AddmW::new(self, 4)
    }
    #[doc = "Bit 5 - < LIN break frame length"]
    #[inline(always)]
    pub fn lblen(&mut self) -> LblenW<'_, Ctl1Spec> {
        LblenW::new(self, 5)
    }
    #[doc = "Bit 6 - < enable LIN break detection interrupt"]
    #[inline(always)]
    pub fn lbdie(&mut self) -> LbdieW<'_, Ctl1Spec> {
        LbdieW::new(self, 6)
    }
    #[doc = "Bit 8 - < last bit clock pulse"]
    #[inline(always)]
    pub fn clen(&mut self) -> ClenW<'_, Ctl1Spec> {
        ClenW::new(self, 8)
    }
    #[doc = "Bit 9 - < clock phase"]
    #[inline(always)]
    pub fn cph(&mut self) -> CphW<'_, Ctl1Spec> {
        CphW::new(self, 9)
    }
    #[doc = "Bit 10 - < clock polarity"]
    #[inline(always)]
    pub fn cpl(&mut self) -> CplW<'_, Ctl1Spec> {
        CplW::new(self, 10)
    }
    #[doc = "Bit 11 - < enable ck pin"]
    #[inline(always)]
    pub fn cken(&mut self) -> CkenW<'_, Ctl1Spec> {
        CkenW::new(self, 11)
    }
    #[doc = "Bits 12:13 - < stop bits length"]
    #[inline(always)]
    pub fn stb(&mut self) -> StbW<'_, Ctl1Spec> {
        StbW::new(self, 12)
    }
    #[doc = "Bit 14 - < enable LIN mode"]
    #[inline(always)]
    pub fn lmen(&mut self) -> LmenW<'_, Ctl1Spec> {
        LmenW::new(self, 14)
    }
    #[doc = "Bit 15 - < swap TX/RX pins"]
    #[inline(always)]
    pub fn strp(&mut self) -> StrpW<'_, Ctl1Spec> {
        StrpW::new(self, 15)
    }
    #[doc = "Bit 16 - < RX pin level inversion"]
    #[inline(always)]
    pub fn rinv(&mut self) -> RinvW<'_, Ctl1Spec> {
        RinvW::new(self, 16)
    }
    #[doc = "Bit 17 - < TX pin level inversion"]
    #[inline(always)]
    pub fn tinv(&mut self) -> TinvW<'_, Ctl1Spec> {
        TinvW::new(self, 17)
    }
    #[doc = "Bit 18 - < data bit level inversion"]
    #[inline(always)]
    pub fn dinv(&mut self) -> DinvW<'_, Ctl1Spec> {
        DinvW::new(self, 18)
    }
    #[doc = "Bit 19 - < most significant bit first"]
    #[inline(always)]
    pub fn msbf(&mut self) -> MsbfW<'_, Ctl1Spec> {
        MsbfW::new(self, 19)
    }
    #[doc = "Bit 23 - < enable receiver timeout"]
    #[inline(always)]
    pub fn rten(&mut self) -> RtenW<'_, Ctl1Spec> {
        RtenW::new(self, 23)
    }
    #[doc = "Bits 24:31 - < address of the USART terminal"]
    #[inline(always)]
    pub fn addr(&mut self) -> AddrW<'_, Ctl1Spec> {
        AddrW::new(self, 24)
    }
}
#[doc = "< USART control register 1\n\nYou can [`read`](crate::Reg::read) this register and get [`ctl1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctl1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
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
