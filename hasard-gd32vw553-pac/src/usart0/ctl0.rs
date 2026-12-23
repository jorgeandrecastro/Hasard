#[doc = "Register `ctl0` reader"]
pub type R = crate::R<Ctl0Spec>;
#[doc = "Register `ctl0` writer"]
pub type W = crate::W<Ctl0Spec>;
#[doc = "Field `uen` reader - < enable USART"]
pub type UenR = crate::BitReader;
#[doc = "Field `uen` writer - < enable USART"]
pub type UenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `uesm` reader - < enable USART in deep-sleep mode"]
pub type UesmR = crate::BitReader;
#[doc = "Field `uesm` writer - < enable USART in deep-sleep mode"]
pub type UesmW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ren` reader - < enable receiver"]
pub type RenR = crate::BitReader;
#[doc = "Field `ren` writer - < enable receiver"]
pub type RenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ten` reader - < enable transmitter"]
pub type TenR = crate::BitReader;
#[doc = "Field `ten` writer - < enable transmitter"]
pub type TenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `idleie` reader - < enable idle line detected interrupt"]
pub type IdleieR = crate::BitReader;
#[doc = "Field `idleie` writer - < enable idle line detected interrupt"]
pub type IdleieW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `rbneie` reader - < enable read data buffer not empty interrupt and overrun error interrupt"]
pub type RbneieR = crate::BitReader;
#[doc = "Field `rbneie` writer - < enable read data buffer not empty interrupt and overrun error interrupt"]
pub type RbneieW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tcie` reader - < enable transmission complete interrupt"]
pub type TcieR = crate::BitReader;
#[doc = "Field `tcie` writer - < enable transmission complete interrupt"]
pub type TcieW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tbeie` reader - < enable transmitter register empty interrupt"]
pub type TbeieR = crate::BitReader;
#[doc = "Field `tbeie` writer - < enable transmitter register empty interrupt"]
pub type TbeieW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `perrie` reader - < enable parity error interrupt"]
pub type PerrieR = crate::BitReader;
#[doc = "Field `perrie` writer - < enable parity error interrupt"]
pub type PerrieW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pm` reader - < parity mode"]
pub type PmR = crate::BitReader;
#[doc = "Field `pm` writer - < parity mode"]
pub type PmW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pcen` reader - < enable parity control"]
pub type PcenR = crate::BitReader;
#[doc = "Field `pcen` writer - < enable parity control"]
pub type PcenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `wm` reader - < wakeup method in mute mode"]
pub type WmR = crate::BitReader;
#[doc = "Field `wm` writer - < wakeup method in mute mode"]
pub type WmW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `wl` reader - < word length"]
pub type WlR = crate::BitReader;
#[doc = "Field `wl` writer - < word length"]
pub type WlW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `men` reader - < enable mute mode"]
pub type MenR = crate::BitReader;
#[doc = "Field `men` writer - < enable mute mode"]
pub type MenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `amie` reader - < enable address match interrupt"]
pub type AmieR = crate::BitReader;
#[doc = "Field `amie` writer - < enable address match interrupt"]
pub type AmieW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ovsmod` reader - < oversample mode"]
pub type OvsmodR = crate::BitReader;
#[doc = "Field `ovsmod` writer - < oversample mode"]
pub type OvsmodW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ded` reader - < enable driver deassertion time"]
pub type DedR = crate::FieldReader;
#[doc = "Field `ded` writer - < enable driver deassertion time"]
pub type DedW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Field `dea` reader - < enable driver assertion time"]
pub type DeaR = crate::FieldReader;
#[doc = "Field `dea` writer - < enable driver assertion time"]
pub type DeaW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Field `rtie` reader - < enable receiver timeout interrupt"]
pub type RtieR = crate::BitReader;
#[doc = "Field `rtie` writer - < enable receiver timeout interrupt"]
pub type RtieW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ebie` reader - < enable end of block interrupt"]
pub type EbieR = crate::BitReader;
#[doc = "Field `ebie` writer - < enable end of block interrupt"]
pub type EbieW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - < enable USART"]
    #[inline(always)]
    pub fn uen(&self) -> UenR {
        UenR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - < enable USART in deep-sleep mode"]
    #[inline(always)]
    pub fn uesm(&self) -> UesmR {
        UesmR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - < enable receiver"]
    #[inline(always)]
    pub fn ren(&self) -> RenR {
        RenR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - < enable transmitter"]
    #[inline(always)]
    pub fn ten(&self) -> TenR {
        TenR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - < enable idle line detected interrupt"]
    #[inline(always)]
    pub fn idleie(&self) -> IdleieR {
        IdleieR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - < enable read data buffer not empty interrupt and overrun error interrupt"]
    #[inline(always)]
    pub fn rbneie(&self) -> RbneieR {
        RbneieR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - < enable transmission complete interrupt"]
    #[inline(always)]
    pub fn tcie(&self) -> TcieR {
        TcieR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - < enable transmitter register empty interrupt"]
    #[inline(always)]
    pub fn tbeie(&self) -> TbeieR {
        TbeieR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - < enable parity error interrupt"]
    #[inline(always)]
    pub fn perrie(&self) -> PerrieR {
        PerrieR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - < parity mode"]
    #[inline(always)]
    pub fn pm(&self) -> PmR {
        PmR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - < enable parity control"]
    #[inline(always)]
    pub fn pcen(&self) -> PcenR {
        PcenR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - < wakeup method in mute mode"]
    #[inline(always)]
    pub fn wm(&self) -> WmR {
        WmR::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - < word length"]
    #[inline(always)]
    pub fn wl(&self) -> WlR {
        WlR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - < enable mute mode"]
    #[inline(always)]
    pub fn men(&self) -> MenR {
        MenR::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - < enable address match interrupt"]
    #[inline(always)]
    pub fn amie(&self) -> AmieR {
        AmieR::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - < oversample mode"]
    #[inline(always)]
    pub fn ovsmod(&self) -> OvsmodR {
        OvsmodR::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bits 16:20 - < enable driver deassertion time"]
    #[inline(always)]
    pub fn ded(&self) -> DedR {
        DedR::new(((self.bits >> 16) & 0x1f) as u8)
    }
    #[doc = "Bits 21:25 - < enable driver assertion time"]
    #[inline(always)]
    pub fn dea(&self) -> DeaR {
        DeaR::new(((self.bits >> 21) & 0x1f) as u8)
    }
    #[doc = "Bit 26 - < enable receiver timeout interrupt"]
    #[inline(always)]
    pub fn rtie(&self) -> RtieR {
        RtieR::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - < enable end of block interrupt"]
    #[inline(always)]
    pub fn ebie(&self) -> EbieR {
        EbieR::new(((self.bits >> 27) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - < enable USART"]
    #[inline(always)]
    pub fn uen(&mut self) -> UenW<'_, Ctl0Spec> {
        UenW::new(self, 0)
    }
    #[doc = "Bit 1 - < enable USART in deep-sleep mode"]
    #[inline(always)]
    pub fn uesm(&mut self) -> UesmW<'_, Ctl0Spec> {
        UesmW::new(self, 1)
    }
    #[doc = "Bit 2 - < enable receiver"]
    #[inline(always)]
    pub fn ren(&mut self) -> RenW<'_, Ctl0Spec> {
        RenW::new(self, 2)
    }
    #[doc = "Bit 3 - < enable transmitter"]
    #[inline(always)]
    pub fn ten(&mut self) -> TenW<'_, Ctl0Spec> {
        TenW::new(self, 3)
    }
    #[doc = "Bit 4 - < enable idle line detected interrupt"]
    #[inline(always)]
    pub fn idleie(&mut self) -> IdleieW<'_, Ctl0Spec> {
        IdleieW::new(self, 4)
    }
    #[doc = "Bit 5 - < enable read data buffer not empty interrupt and overrun error interrupt"]
    #[inline(always)]
    pub fn rbneie(&mut self) -> RbneieW<'_, Ctl0Spec> {
        RbneieW::new(self, 5)
    }
    #[doc = "Bit 6 - < enable transmission complete interrupt"]
    #[inline(always)]
    pub fn tcie(&mut self) -> TcieW<'_, Ctl0Spec> {
        TcieW::new(self, 6)
    }
    #[doc = "Bit 7 - < enable transmitter register empty interrupt"]
    #[inline(always)]
    pub fn tbeie(&mut self) -> TbeieW<'_, Ctl0Spec> {
        TbeieW::new(self, 7)
    }
    #[doc = "Bit 8 - < enable parity error interrupt"]
    #[inline(always)]
    pub fn perrie(&mut self) -> PerrieW<'_, Ctl0Spec> {
        PerrieW::new(self, 8)
    }
    #[doc = "Bit 9 - < parity mode"]
    #[inline(always)]
    pub fn pm(&mut self) -> PmW<'_, Ctl0Spec> {
        PmW::new(self, 9)
    }
    #[doc = "Bit 10 - < enable parity control"]
    #[inline(always)]
    pub fn pcen(&mut self) -> PcenW<'_, Ctl0Spec> {
        PcenW::new(self, 10)
    }
    #[doc = "Bit 11 - < wakeup method in mute mode"]
    #[inline(always)]
    pub fn wm(&mut self) -> WmW<'_, Ctl0Spec> {
        WmW::new(self, 11)
    }
    #[doc = "Bit 12 - < word length"]
    #[inline(always)]
    pub fn wl(&mut self) -> WlW<'_, Ctl0Spec> {
        WlW::new(self, 12)
    }
    #[doc = "Bit 13 - < enable mute mode"]
    #[inline(always)]
    pub fn men(&mut self) -> MenW<'_, Ctl0Spec> {
        MenW::new(self, 13)
    }
    #[doc = "Bit 14 - < enable address match interrupt"]
    #[inline(always)]
    pub fn amie(&mut self) -> AmieW<'_, Ctl0Spec> {
        AmieW::new(self, 14)
    }
    #[doc = "Bit 15 - < oversample mode"]
    #[inline(always)]
    pub fn ovsmod(&mut self) -> OvsmodW<'_, Ctl0Spec> {
        OvsmodW::new(self, 15)
    }
    #[doc = "Bits 16:20 - < enable driver deassertion time"]
    #[inline(always)]
    pub fn ded(&mut self) -> DedW<'_, Ctl0Spec> {
        DedW::new(self, 16)
    }
    #[doc = "Bits 21:25 - < enable driver assertion time"]
    #[inline(always)]
    pub fn dea(&mut self) -> DeaW<'_, Ctl0Spec> {
        DeaW::new(self, 21)
    }
    #[doc = "Bit 26 - < enable receiver timeout interrupt"]
    #[inline(always)]
    pub fn rtie(&mut self) -> RtieW<'_, Ctl0Spec> {
        RtieW::new(self, 26)
    }
    #[doc = "Bit 27 - < enable end of block interrupt"]
    #[inline(always)]
    pub fn ebie(&mut self) -> EbieW<'_, Ctl0Spec> {
        EbieW::new(self, 27)
    }
}
#[doc = "< USART control register 0\n\nYou can [`read`](crate::Reg::read) this register and get [`ctl0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctl0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ctl0Spec;
impl crate::RegisterSpec for Ctl0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ctl0::R`](R) reader structure"]
impl crate::Readable for Ctl0Spec {}
#[doc = "`write(|w| ..)` method takes [`ctl0::W`](W) writer structure"]
impl crate::Writable for Ctl0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ctl0 to value 0"]
impl crate::Resettable for Ctl0Spec {}
