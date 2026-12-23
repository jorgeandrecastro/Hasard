#[doc = "Register `ctl2` reader"]
pub type R = crate::R<Ctl2Spec>;
#[doc = "Register `ctl2` writer"]
pub type W = crate::W<Ctl2Spec>;
#[doc = "Field `errie` reader - < enable error interrupt in multibuffer communication"]
pub type ErrieR = crate::BitReader;
#[doc = "Field `errie` writer - < enable error interrupt in multibuffer communication"]
pub type ErrieW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `iren` reader - < enable IrDA mode"]
pub type IrenR = crate::BitReader;
#[doc = "Field `iren` writer - < enable IrDA mode"]
pub type IrenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `irlp` reader - < IrDA low-power"]
pub type IrlpR = crate::BitReader;
#[doc = "Field `irlp` writer - < IrDA low-power"]
pub type IrlpW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `hden` reader - < enable half-duplex"]
pub type HdenR = crate::BitReader;
#[doc = "Field `hden` writer - < enable half-duplex"]
pub type HdenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `nken` reader - < enable NACK in smartcard mode"]
pub type NkenR = crate::BitReader;
#[doc = "Field `nken` writer - < enable NACK in smartcard mode"]
pub type NkenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `scen` reader - < enable smartcard mode"]
pub type ScenR = crate::BitReader;
#[doc = "Field `scen` writer - < enable smartcard mode"]
pub type ScenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `denr` reader - < enable DMA for reception"]
pub type DenrR = crate::BitReader;
#[doc = "Field `denr` writer - < enable DMA for reception"]
pub type DenrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `dent` reader - < enable DMA for transmission"]
pub type DentR = crate::BitReader;
#[doc = "Field `dent` writer - < enable DMA for transmission"]
pub type DentW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `rtsen` reader - < enable RTS"]
pub type RtsenR = crate::BitReader;
#[doc = "Field `rtsen` writer - < enable RTS"]
pub type RtsenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ctsen` reader - < enable CTS"]
pub type CtsenR = crate::BitReader;
#[doc = "Field `ctsen` writer - < enable CTS"]
pub type CtsenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ctsie` reader - < enable CTS interrupt"]
pub type CtsieR = crate::BitReader;
#[doc = "Field `ctsie` writer - < enable CTS interrupt"]
pub type CtsieW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `osb` reader - < one sample bit mode"]
pub type OsbR = crate::BitReader;
#[doc = "Field `osb` writer - < one sample bit mode"]
pub type OsbW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ovrd` reader - < disable overrun"]
pub type OvrdR = crate::BitReader;
#[doc = "Field `ovrd` writer - < disable overrun"]
pub type OvrdW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ddre` reader - < disable DMA on reception error"]
pub type DdreR = crate::BitReader;
#[doc = "Field `ddre` writer - < disable DMA on reception error"]
pub type DdreW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `dem` reader - < enable driver mode"]
pub type DemR = crate::BitReader;
#[doc = "Field `dem` writer - < enable driver mode"]
pub type DemW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `dep` reader - < enable driver polarity mode"]
pub type DepR = crate::BitReader;
#[doc = "Field `dep` writer - < enable driver polarity mode"]
pub type DepW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `scrtnum` reader - < smartcard auto-retry number"]
pub type ScrtnumR = crate::FieldReader;
#[doc = "Field `scrtnum` writer - < smartcard auto-retry number"]
pub type ScrtnumW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `wum` reader - < wakeup mode from deep-sleep mode"]
pub type WumR = crate::FieldReader;
#[doc = "Field `wum` writer - < wakeup mode from deep-sleep mode"]
pub type WumW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `wuie` reader - < enable wakeup from deep-sleep mode interrupt"]
pub type WuieR = crate::BitReader;
#[doc = "Field `wuie` writer - < enable wakeup from deep-sleep mode interrupt"]
pub type WuieW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - < enable error interrupt in multibuffer communication"]
    #[inline(always)]
    pub fn errie(&self) -> ErrieR {
        ErrieR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - < enable IrDA mode"]
    #[inline(always)]
    pub fn iren(&self) -> IrenR {
        IrenR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - < IrDA low-power"]
    #[inline(always)]
    pub fn irlp(&self) -> IrlpR {
        IrlpR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - < enable half-duplex"]
    #[inline(always)]
    pub fn hden(&self) -> HdenR {
        HdenR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - < enable NACK in smartcard mode"]
    #[inline(always)]
    pub fn nken(&self) -> NkenR {
        NkenR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - < enable smartcard mode"]
    #[inline(always)]
    pub fn scen(&self) -> ScenR {
        ScenR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - < enable DMA for reception"]
    #[inline(always)]
    pub fn denr(&self) -> DenrR {
        DenrR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - < enable DMA for transmission"]
    #[inline(always)]
    pub fn dent(&self) -> DentR {
        DentR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - < enable RTS"]
    #[inline(always)]
    pub fn rtsen(&self) -> RtsenR {
        RtsenR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - < enable CTS"]
    #[inline(always)]
    pub fn ctsen(&self) -> CtsenR {
        CtsenR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - < enable CTS interrupt"]
    #[inline(always)]
    pub fn ctsie(&self) -> CtsieR {
        CtsieR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - < one sample bit mode"]
    #[inline(always)]
    pub fn osb(&self) -> OsbR {
        OsbR::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - < disable overrun"]
    #[inline(always)]
    pub fn ovrd(&self) -> OvrdR {
        OvrdR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - < disable DMA on reception error"]
    #[inline(always)]
    pub fn ddre(&self) -> DdreR {
        DdreR::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - < enable driver mode"]
    #[inline(always)]
    pub fn dem(&self) -> DemR {
        DemR::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - < enable driver polarity mode"]
    #[inline(always)]
    pub fn dep(&self) -> DepR {
        DepR::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bits 17:19 - < smartcard auto-retry number"]
    #[inline(always)]
    pub fn scrtnum(&self) -> ScrtnumR {
        ScrtnumR::new(((self.bits >> 17) & 7) as u8)
    }
    #[doc = "Bits 20:21 - < wakeup mode from deep-sleep mode"]
    #[inline(always)]
    pub fn wum(&self) -> WumR {
        WumR::new(((self.bits >> 20) & 3) as u8)
    }
    #[doc = "Bit 22 - < enable wakeup from deep-sleep mode interrupt"]
    #[inline(always)]
    pub fn wuie(&self) -> WuieR {
        WuieR::new(((self.bits >> 22) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - < enable error interrupt in multibuffer communication"]
    #[inline(always)]
    pub fn errie(&mut self) -> ErrieW<'_, Ctl2Spec> {
        ErrieW::new(self, 0)
    }
    #[doc = "Bit 1 - < enable IrDA mode"]
    #[inline(always)]
    pub fn iren(&mut self) -> IrenW<'_, Ctl2Spec> {
        IrenW::new(self, 1)
    }
    #[doc = "Bit 2 - < IrDA low-power"]
    #[inline(always)]
    pub fn irlp(&mut self) -> IrlpW<'_, Ctl2Spec> {
        IrlpW::new(self, 2)
    }
    #[doc = "Bit 3 - < enable half-duplex"]
    #[inline(always)]
    pub fn hden(&mut self) -> HdenW<'_, Ctl2Spec> {
        HdenW::new(self, 3)
    }
    #[doc = "Bit 4 - < enable NACK in smartcard mode"]
    #[inline(always)]
    pub fn nken(&mut self) -> NkenW<'_, Ctl2Spec> {
        NkenW::new(self, 4)
    }
    #[doc = "Bit 5 - < enable smartcard mode"]
    #[inline(always)]
    pub fn scen(&mut self) -> ScenW<'_, Ctl2Spec> {
        ScenW::new(self, 5)
    }
    #[doc = "Bit 6 - < enable DMA for reception"]
    #[inline(always)]
    pub fn denr(&mut self) -> DenrW<'_, Ctl2Spec> {
        DenrW::new(self, 6)
    }
    #[doc = "Bit 7 - < enable DMA for transmission"]
    #[inline(always)]
    pub fn dent(&mut self) -> DentW<'_, Ctl2Spec> {
        DentW::new(self, 7)
    }
    #[doc = "Bit 8 - < enable RTS"]
    #[inline(always)]
    pub fn rtsen(&mut self) -> RtsenW<'_, Ctl2Spec> {
        RtsenW::new(self, 8)
    }
    #[doc = "Bit 9 - < enable CTS"]
    #[inline(always)]
    pub fn ctsen(&mut self) -> CtsenW<'_, Ctl2Spec> {
        CtsenW::new(self, 9)
    }
    #[doc = "Bit 10 - < enable CTS interrupt"]
    #[inline(always)]
    pub fn ctsie(&mut self) -> CtsieW<'_, Ctl2Spec> {
        CtsieW::new(self, 10)
    }
    #[doc = "Bit 11 - < one sample bit mode"]
    #[inline(always)]
    pub fn osb(&mut self) -> OsbW<'_, Ctl2Spec> {
        OsbW::new(self, 11)
    }
    #[doc = "Bit 12 - < disable overrun"]
    #[inline(always)]
    pub fn ovrd(&mut self) -> OvrdW<'_, Ctl2Spec> {
        OvrdW::new(self, 12)
    }
    #[doc = "Bit 13 - < disable DMA on reception error"]
    #[inline(always)]
    pub fn ddre(&mut self) -> DdreW<'_, Ctl2Spec> {
        DdreW::new(self, 13)
    }
    #[doc = "Bit 14 - < enable driver mode"]
    #[inline(always)]
    pub fn dem(&mut self) -> DemW<'_, Ctl2Spec> {
        DemW::new(self, 14)
    }
    #[doc = "Bit 15 - < enable driver polarity mode"]
    #[inline(always)]
    pub fn dep(&mut self) -> DepW<'_, Ctl2Spec> {
        DepW::new(self, 15)
    }
    #[doc = "Bits 17:19 - < smartcard auto-retry number"]
    #[inline(always)]
    pub fn scrtnum(&mut self) -> ScrtnumW<'_, Ctl2Spec> {
        ScrtnumW::new(self, 17)
    }
    #[doc = "Bits 20:21 - < wakeup mode from deep-sleep mode"]
    #[inline(always)]
    pub fn wum(&mut self) -> WumW<'_, Ctl2Spec> {
        WumW::new(self, 20)
    }
    #[doc = "Bit 22 - < enable wakeup from deep-sleep mode interrupt"]
    #[inline(always)]
    pub fn wuie(&mut self) -> WuieW<'_, Ctl2Spec> {
        WuieW::new(self, 22)
    }
}
#[doc = "< USART control register 2\n\nYou can [`read`](crate::Reg::read) this register and get [`ctl2::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctl2::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ctl2Spec;
impl crate::RegisterSpec for Ctl2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ctl2::R`](R) reader structure"]
impl crate::Readable for Ctl2Spec {}
#[doc = "`write(|w| ..)` method takes [`ctl2::W`](W) writer structure"]
impl crate::Writable for Ctl2Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ctl2 to value 0"]
impl crate::Resettable for Ctl2Spec {}
