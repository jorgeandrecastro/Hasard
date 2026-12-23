#[doc = "Register `stat` reader"]
pub type R = crate::R<StatSpec>;
#[doc = "Register `stat` writer"]
pub type W = crate::W<StatSpec>;
#[doc = "Field `perr` reader - < parity error flag"]
pub type PerrR = crate::BitReader;
#[doc = "Field `perr` writer - < parity error flag"]
pub type PerrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ferr` reader - < frame error flag"]
pub type FerrR = crate::BitReader;
#[doc = "Field `ferr` writer - < frame error flag"]
pub type FerrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `nerr` reader - < noise error flag"]
pub type NerrR = crate::BitReader;
#[doc = "Field `nerr` writer - < noise error flag"]
pub type NerrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `orerr` reader - < overrun error"]
pub type OrerrR = crate::BitReader;
#[doc = "Field `orerr` writer - < overrun error"]
pub type OrerrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `idlef` reader - < idle line detected flag"]
pub type IdlefR = crate::BitReader;
#[doc = "Field `idlef` writer - < idle line detected flag"]
pub type IdlefW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `rbne` reader - < read data buffer not empty"]
pub type RbneR = crate::BitReader;
#[doc = "Field `rbne` writer - < read data buffer not empty"]
pub type RbneW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tc` reader - < transmission completed"]
pub type TcR = crate::BitReader;
#[doc = "Field `tc` writer - < transmission completed"]
pub type TcW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tbe` reader - < transmit data register empty"]
pub type TbeR = crate::BitReader;
#[doc = "Field `tbe` writer - < transmit data register empty"]
pub type TbeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `lbdf` reader - < LIN break detected flag"]
pub type LbdfR = crate::BitReader;
#[doc = "Field `lbdf` writer - < LIN break detected flag"]
pub type LbdfW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ctsf` reader - < CTS change flag"]
pub type CtsfR = crate::BitReader;
#[doc = "Field `ctsf` writer - < CTS change flag"]
pub type CtsfW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `cts` reader - < CTS level"]
pub type CtsR = crate::BitReader;
#[doc = "Field `cts` writer - < CTS level"]
pub type CtsW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `rtf` reader - < receiver timeout flag"]
pub type RtfR = crate::BitReader;
#[doc = "Field `rtf` writer - < receiver timeout flag"]
pub type RtfW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ebf` reader - < end of block flag"]
pub type EbfR = crate::BitReader;
#[doc = "Field `ebf` writer - < end of block flag"]
pub type EbfW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `bsy` reader - < busy flag"]
pub type BsyR = crate::BitReader;
#[doc = "Field `bsy` writer - < busy flag"]
pub type BsyW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `amf` reader - < address match flag"]
pub type AmfR = crate::BitReader;
#[doc = "Field `amf` writer - < address match flag"]
pub type AmfW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `sbf` reader - < send break flag"]
pub type SbfR = crate::BitReader;
#[doc = "Field `sbf` writer - < send break flag"]
pub type SbfW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `rwu` reader - < receiver wakeup from mute mode"]
pub type RwuR = crate::BitReader;
#[doc = "Field `rwu` writer - < receiver wakeup from mute mode"]
pub type RwuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `wuf` reader - < wakeup from deep-sleep mode flag"]
pub type WufR = crate::BitReader;
#[doc = "Field `wuf` writer - < wakeup from deep-sleep mode flag"]
pub type WufW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tea` reader - < transmit enable acknowledge flag"]
pub type TeaR = crate::BitReader;
#[doc = "Field `tea` writer - < transmit enable acknowledge flag"]
pub type TeaW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `rea` reader - < receive enable acknowledge flag"]
pub type ReaR = crate::BitReader;
#[doc = "Field `rea` writer - < receive enable acknowledge flag"]
pub type ReaW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - < parity error flag"]
    #[inline(always)]
    pub fn perr(&self) -> PerrR {
        PerrR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - < frame error flag"]
    #[inline(always)]
    pub fn ferr(&self) -> FerrR {
        FerrR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - < noise error flag"]
    #[inline(always)]
    pub fn nerr(&self) -> NerrR {
        NerrR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - < overrun error"]
    #[inline(always)]
    pub fn orerr(&self) -> OrerrR {
        OrerrR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - < idle line detected flag"]
    #[inline(always)]
    pub fn idlef(&self) -> IdlefR {
        IdlefR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - < read data buffer not empty"]
    #[inline(always)]
    pub fn rbne(&self) -> RbneR {
        RbneR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - < transmission completed"]
    #[inline(always)]
    pub fn tc(&self) -> TcR {
        TcR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - < transmit data register empty"]
    #[inline(always)]
    pub fn tbe(&self) -> TbeR {
        TbeR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - < LIN break detected flag"]
    #[inline(always)]
    pub fn lbdf(&self) -> LbdfR {
        LbdfR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - < CTS change flag"]
    #[inline(always)]
    pub fn ctsf(&self) -> CtsfR {
        CtsfR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - < CTS level"]
    #[inline(always)]
    pub fn cts(&self) -> CtsR {
        CtsR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - < receiver timeout flag"]
    #[inline(always)]
    pub fn rtf(&self) -> RtfR {
        RtfR::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - < end of block flag"]
    #[inline(always)]
    pub fn ebf(&self) -> EbfR {
        EbfR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 16 - < busy flag"]
    #[inline(always)]
    pub fn bsy(&self) -> BsyR {
        BsyR::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - < address match flag"]
    #[inline(always)]
    pub fn amf(&self) -> AmfR {
        AmfR::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - < send break flag"]
    #[inline(always)]
    pub fn sbf(&self) -> SbfR {
        SbfR::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - < receiver wakeup from mute mode"]
    #[inline(always)]
    pub fn rwu(&self) -> RwuR {
        RwuR::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - < wakeup from deep-sleep mode flag"]
    #[inline(always)]
    pub fn wuf(&self) -> WufR {
        WufR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - < transmit enable acknowledge flag"]
    #[inline(always)]
    pub fn tea(&self) -> TeaR {
        TeaR::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - < receive enable acknowledge flag"]
    #[inline(always)]
    pub fn rea(&self) -> ReaR {
        ReaR::new(((self.bits >> 22) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - < parity error flag"]
    #[inline(always)]
    pub fn perr(&mut self) -> PerrW<'_, StatSpec> {
        PerrW::new(self, 0)
    }
    #[doc = "Bit 1 - < frame error flag"]
    #[inline(always)]
    pub fn ferr(&mut self) -> FerrW<'_, StatSpec> {
        FerrW::new(self, 1)
    }
    #[doc = "Bit 2 - < noise error flag"]
    #[inline(always)]
    pub fn nerr(&mut self) -> NerrW<'_, StatSpec> {
        NerrW::new(self, 2)
    }
    #[doc = "Bit 3 - < overrun error"]
    #[inline(always)]
    pub fn orerr(&mut self) -> OrerrW<'_, StatSpec> {
        OrerrW::new(self, 3)
    }
    #[doc = "Bit 4 - < idle line detected flag"]
    #[inline(always)]
    pub fn idlef(&mut self) -> IdlefW<'_, StatSpec> {
        IdlefW::new(self, 4)
    }
    #[doc = "Bit 5 - < read data buffer not empty"]
    #[inline(always)]
    pub fn rbne(&mut self) -> RbneW<'_, StatSpec> {
        RbneW::new(self, 5)
    }
    #[doc = "Bit 6 - < transmission completed"]
    #[inline(always)]
    pub fn tc(&mut self) -> TcW<'_, StatSpec> {
        TcW::new(self, 6)
    }
    #[doc = "Bit 7 - < transmit data register empty"]
    #[inline(always)]
    pub fn tbe(&mut self) -> TbeW<'_, StatSpec> {
        TbeW::new(self, 7)
    }
    #[doc = "Bit 8 - < LIN break detected flag"]
    #[inline(always)]
    pub fn lbdf(&mut self) -> LbdfW<'_, StatSpec> {
        LbdfW::new(self, 8)
    }
    #[doc = "Bit 9 - < CTS change flag"]
    #[inline(always)]
    pub fn ctsf(&mut self) -> CtsfW<'_, StatSpec> {
        CtsfW::new(self, 9)
    }
    #[doc = "Bit 10 - < CTS level"]
    #[inline(always)]
    pub fn cts(&mut self) -> CtsW<'_, StatSpec> {
        CtsW::new(self, 10)
    }
    #[doc = "Bit 11 - < receiver timeout flag"]
    #[inline(always)]
    pub fn rtf(&mut self) -> RtfW<'_, StatSpec> {
        RtfW::new(self, 11)
    }
    #[doc = "Bit 12 - < end of block flag"]
    #[inline(always)]
    pub fn ebf(&mut self) -> EbfW<'_, StatSpec> {
        EbfW::new(self, 12)
    }
    #[doc = "Bit 16 - < busy flag"]
    #[inline(always)]
    pub fn bsy(&mut self) -> BsyW<'_, StatSpec> {
        BsyW::new(self, 16)
    }
    #[doc = "Bit 17 - < address match flag"]
    #[inline(always)]
    pub fn amf(&mut self) -> AmfW<'_, StatSpec> {
        AmfW::new(self, 17)
    }
    #[doc = "Bit 18 - < send break flag"]
    #[inline(always)]
    pub fn sbf(&mut self) -> SbfW<'_, StatSpec> {
        SbfW::new(self, 18)
    }
    #[doc = "Bit 19 - < receiver wakeup from mute mode"]
    #[inline(always)]
    pub fn rwu(&mut self) -> RwuW<'_, StatSpec> {
        RwuW::new(self, 19)
    }
    #[doc = "Bit 20 - < wakeup from deep-sleep mode flag"]
    #[inline(always)]
    pub fn wuf(&mut self) -> WufW<'_, StatSpec> {
        WufW::new(self, 20)
    }
    #[doc = "Bit 21 - < transmit enable acknowledge flag"]
    #[inline(always)]
    pub fn tea(&mut self) -> TeaW<'_, StatSpec> {
        TeaW::new(self, 21)
    }
    #[doc = "Bit 22 - < receive enable acknowledge flag"]
    #[inline(always)]
    pub fn rea(&mut self) -> ReaW<'_, StatSpec> {
        ReaW::new(self, 22)
    }
}
#[doc = "< USART status register\n\nYou can [`read`](crate::Reg::read) this register and get [`stat::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`stat::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct StatSpec;
impl crate::RegisterSpec for StatSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`stat::R`](R) reader structure"]
impl crate::Readable for StatSpec {}
#[doc = "`write(|w| ..)` method takes [`stat::W`](W) writer structure"]
impl crate::Writable for StatSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets stat to value 0"]
impl crate::Resettable for StatSpec {}
