#[doc = "Register `intc` reader"]
pub type R = crate::R<IntcSpec>;
#[doc = "Register `intc` writer"]
pub type W = crate::W<IntcSpec>;
#[doc = "Field `pec` reader - < clear parity error"]
pub type PecR = crate::BitReader;
#[doc = "Field `pec` writer - < clear parity error"]
pub type PecW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `fec` reader - < clear frame error flag"]
pub type FecR = crate::BitReader;
#[doc = "Field `fec` writer - < clear frame error flag"]
pub type FecW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `nec` reader - < clear noise detected"]
pub type NecR = crate::BitReader;
#[doc = "Field `nec` writer - < clear noise detected"]
pub type NecW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `orec` reader - < clear overrun error"]
pub type OrecR = crate::BitReader;
#[doc = "Field `orec` writer - < clear overrun error"]
pub type OrecW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `idlec` reader - < clear idle line detected"]
pub type IdlecR = crate::BitReader;
#[doc = "Field `idlec` writer - < clear idle line detected"]
pub type IdlecW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tcc` reader - < clear transmission complete"]
pub type TccR = crate::BitReader;
#[doc = "Field `tcc` writer - < clear transmission complete"]
pub type TccW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `lbdc` reader - < clear LIN break detected"]
pub type LbdcR = crate::BitReader;
#[doc = "Field `lbdc` writer - < clear LIN break detected"]
pub type LbdcW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ctsc` reader - < clear CTS change"]
pub type CtscR = crate::BitReader;
#[doc = "Field `ctsc` writer - < clear CTS change"]
pub type CtscW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `rtc` reader - < clear receiver timeout"]
pub type RtcR = crate::BitReader;
#[doc = "Field `rtc` writer - < clear receiver timeout"]
pub type RtcW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ebc` reader - < clear end of timeout"]
pub type EbcR = crate::BitReader;
#[doc = "Field `ebc` writer - < clear end of timeout"]
pub type EbcW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `amc` reader - < clear address match"]
pub type AmcR = crate::BitReader;
#[doc = "Field `amc` writer - < clear address match"]
pub type AmcW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `wuc` reader - < clear wakeup from deep-sleep mode"]
pub type WucR = crate::BitReader;
#[doc = "Field `wuc` writer - < clear wakeup from deep-sleep mode"]
pub type WucW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - < clear parity error"]
    #[inline(always)]
    pub fn pec(&self) -> PecR {
        PecR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - < clear frame error flag"]
    #[inline(always)]
    pub fn fec(&self) -> FecR {
        FecR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - < clear noise detected"]
    #[inline(always)]
    pub fn nec(&self) -> NecR {
        NecR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - < clear overrun error"]
    #[inline(always)]
    pub fn orec(&self) -> OrecR {
        OrecR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - < clear idle line detected"]
    #[inline(always)]
    pub fn idlec(&self) -> IdlecR {
        IdlecR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 6 - < clear transmission complete"]
    #[inline(always)]
    pub fn tcc(&self) -> TccR {
        TccR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 8 - < clear LIN break detected"]
    #[inline(always)]
    pub fn lbdc(&self) -> LbdcR {
        LbdcR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - < clear CTS change"]
    #[inline(always)]
    pub fn ctsc(&self) -> CtscR {
        CtscR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 11 - < clear receiver timeout"]
    #[inline(always)]
    pub fn rtc(&self) -> RtcR {
        RtcR::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - < clear end of timeout"]
    #[inline(always)]
    pub fn ebc(&self) -> EbcR {
        EbcR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 17 - < clear address match"]
    #[inline(always)]
    pub fn amc(&self) -> AmcR {
        AmcR::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 20 - < clear wakeup from deep-sleep mode"]
    #[inline(always)]
    pub fn wuc(&self) -> WucR {
        WucR::new(((self.bits >> 20) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - < clear parity error"]
    #[inline(always)]
    pub fn pec(&mut self) -> PecW<'_, IntcSpec> {
        PecW::new(self, 0)
    }
    #[doc = "Bit 1 - < clear frame error flag"]
    #[inline(always)]
    pub fn fec(&mut self) -> FecW<'_, IntcSpec> {
        FecW::new(self, 1)
    }
    #[doc = "Bit 2 - < clear noise detected"]
    #[inline(always)]
    pub fn nec(&mut self) -> NecW<'_, IntcSpec> {
        NecW::new(self, 2)
    }
    #[doc = "Bit 3 - < clear overrun error"]
    #[inline(always)]
    pub fn orec(&mut self) -> OrecW<'_, IntcSpec> {
        OrecW::new(self, 3)
    }
    #[doc = "Bit 4 - < clear idle line detected"]
    #[inline(always)]
    pub fn idlec(&mut self) -> IdlecW<'_, IntcSpec> {
        IdlecW::new(self, 4)
    }
    #[doc = "Bit 6 - < clear transmission complete"]
    #[inline(always)]
    pub fn tcc(&mut self) -> TccW<'_, IntcSpec> {
        TccW::new(self, 6)
    }
    #[doc = "Bit 8 - < clear LIN break detected"]
    #[inline(always)]
    pub fn lbdc(&mut self) -> LbdcW<'_, IntcSpec> {
        LbdcW::new(self, 8)
    }
    #[doc = "Bit 9 - < clear CTS change"]
    #[inline(always)]
    pub fn ctsc(&mut self) -> CtscW<'_, IntcSpec> {
        CtscW::new(self, 9)
    }
    #[doc = "Bit 11 - < clear receiver timeout"]
    #[inline(always)]
    pub fn rtc(&mut self) -> RtcW<'_, IntcSpec> {
        RtcW::new(self, 11)
    }
    #[doc = "Bit 12 - < clear end of timeout"]
    #[inline(always)]
    pub fn ebc(&mut self) -> EbcW<'_, IntcSpec> {
        EbcW::new(self, 12)
    }
    #[doc = "Bit 17 - < clear address match"]
    #[inline(always)]
    pub fn amc(&mut self) -> AmcW<'_, IntcSpec> {
        AmcW::new(self, 17)
    }
    #[doc = "Bit 20 - < clear wakeup from deep-sleep mode"]
    #[inline(always)]
    pub fn wuc(&mut self) -> WucW<'_, IntcSpec> {
        WucW::new(self, 20)
    }
}
#[doc = "< USART status clear register\n\nYou can [`read`](crate::Reg::read) this register and get [`intc::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`intc::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IntcSpec;
impl crate::RegisterSpec for IntcSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`intc::R`](R) reader structure"]
impl crate::Readable for IntcSpec {}
#[doc = "`write(|w| ..)` method takes [`intc::W`](W) writer structure"]
impl crate::Writable for IntcSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets intc to value 0"]
impl crate::Resettable for IntcSpec {}
