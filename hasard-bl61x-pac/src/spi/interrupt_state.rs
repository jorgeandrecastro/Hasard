#[doc = "Register `interrupt_state` reader"]
pub type R = crate::R<InterruptStateSpec>;
#[doc = "Register `interrupt_state` writer"]
pub type W = crate::W<InterruptStateSpec>;
#[doc = "Field `spi_end_int` reader - "]
pub type SpiEndIntR = crate::BitReader;
#[doc = "Field `spi_end_int` writer - "]
pub type SpiEndIntW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `spi_txf_int` reader - "]
pub type SpiTxfIntR = crate::BitReader;
#[doc = "Field `spi_txf_int` writer - "]
pub type SpiTxfIntW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `spi_rxf_int` reader - "]
pub type SpiRxfIntR = crate::BitReader;
#[doc = "Field `spi_rxf_int` writer - "]
pub type SpiRxfIntW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `spi_sto_int` reader - "]
pub type SpiStoIntR = crate::BitReader;
#[doc = "Field `spi_sto_int` writer - "]
pub type SpiStoIntW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `spi_txu_int` reader - "]
pub type SpiTxuIntR = crate::BitReader;
#[doc = "Field `spi_txu_int` writer - "]
pub type SpiTxuIntW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `spi_fer_int` reader - "]
pub type SpiFerIntR = crate::BitReader;
#[doc = "Field `spi_fer_int` writer - "]
pub type SpiFerIntW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `spi_cr_spi_end_mask` reader - "]
pub type SpiCrSpiEndMaskR = crate::BitReader;
#[doc = "Field `spi_cr_spi_end_mask` writer - "]
pub type SpiCrSpiEndMaskW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `spi_cr_spi_txf_mask` reader - "]
pub type SpiCrSpiTxfMaskR = crate::BitReader;
#[doc = "Field `spi_cr_spi_txf_mask` writer - "]
pub type SpiCrSpiTxfMaskW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `spi_cr_spi_rxf_mask` reader - "]
pub type SpiCrSpiRxfMaskR = crate::BitReader;
#[doc = "Field `spi_cr_spi_rxf_mask` writer - "]
pub type SpiCrSpiRxfMaskW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `spi_cr_spi_sto_mask` reader - "]
pub type SpiCrSpiStoMaskR = crate::BitReader;
#[doc = "Field `spi_cr_spi_sto_mask` writer - "]
pub type SpiCrSpiStoMaskW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `spi_cr_spi_txu_mask` reader - "]
pub type SpiCrSpiTxuMaskR = crate::BitReader;
#[doc = "Field `spi_cr_spi_txu_mask` writer - "]
pub type SpiCrSpiTxuMaskW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `spi_cr_spi_fer_mask` reader - "]
pub type SpiCrSpiFerMaskR = crate::BitReader;
#[doc = "Field `spi_cr_spi_fer_mask` writer - "]
pub type SpiCrSpiFerMaskW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `spi_cr_spi_end_clr` reader - "]
pub type SpiCrSpiEndClrR = crate::BitReader;
#[doc = "Field `spi_cr_spi_end_clr` writer - "]
pub type SpiCrSpiEndClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `spi_cr_spi_sto_clr` reader - "]
pub type SpiCrSpiStoClrR = crate::BitReader;
#[doc = "Field `spi_cr_spi_sto_clr` writer - "]
pub type SpiCrSpiStoClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `spi_cr_spi_txu_clr` reader - "]
pub type SpiCrSpiTxuClrR = crate::BitReader;
#[doc = "Field `spi_cr_spi_txu_clr` writer - "]
pub type SpiCrSpiTxuClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `spi_cr_spi_end_en` reader - "]
pub type SpiCrSpiEndEnR = crate::BitReader;
#[doc = "Field `spi_cr_spi_end_en` writer - "]
pub type SpiCrSpiEndEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `spi_cr_spi_txf_en` reader - "]
pub type SpiCrSpiTxfEnR = crate::BitReader;
#[doc = "Field `spi_cr_spi_txf_en` writer - "]
pub type SpiCrSpiTxfEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `spi_cr_spi_rxf_en` reader - "]
pub type SpiCrSpiRxfEnR = crate::BitReader;
#[doc = "Field `spi_cr_spi_rxf_en` writer - "]
pub type SpiCrSpiRxfEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `spi_cr_spi_sto_en` reader - "]
pub type SpiCrSpiStoEnR = crate::BitReader;
#[doc = "Field `spi_cr_spi_sto_en` writer - "]
pub type SpiCrSpiStoEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `spi_cr_spi_txu_en` reader - "]
pub type SpiCrSpiTxuEnR = crate::BitReader;
#[doc = "Field `spi_cr_spi_txu_en` writer - "]
pub type SpiCrSpiTxuEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `spi_cr_spi_fer_en` reader - "]
pub type SpiCrSpiFerEnR = crate::BitReader;
#[doc = "Field `spi_cr_spi_fer_en` writer - "]
pub type SpiCrSpiFerEnW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn spi_end_int(&self) -> SpiEndIntR {
        SpiEndIntR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn spi_txf_int(&self) -> SpiTxfIntR {
        SpiTxfIntR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn spi_rxf_int(&self) -> SpiRxfIntR {
        SpiRxfIntR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn spi_sto_int(&self) -> SpiStoIntR {
        SpiStoIntR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn spi_txu_int(&self) -> SpiTxuIntR {
        SpiTxuIntR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn spi_fer_int(&self) -> SpiFerIntR {
        SpiFerIntR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn spi_cr_spi_end_mask(&self) -> SpiCrSpiEndMaskR {
        SpiCrSpiEndMaskR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn spi_cr_spi_txf_mask(&self) -> SpiCrSpiTxfMaskR {
        SpiCrSpiTxfMaskR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn spi_cr_spi_rxf_mask(&self) -> SpiCrSpiRxfMaskR {
        SpiCrSpiRxfMaskR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn spi_cr_spi_sto_mask(&self) -> SpiCrSpiStoMaskR {
        SpiCrSpiStoMaskR::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn spi_cr_spi_txu_mask(&self) -> SpiCrSpiTxuMaskR {
        SpiCrSpiTxuMaskR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn spi_cr_spi_fer_mask(&self) -> SpiCrSpiFerMaskR {
        SpiCrSpiFerMaskR::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn spi_cr_spi_end_clr(&self) -> SpiCrSpiEndClrR {
        SpiCrSpiEndClrR::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 19"]
    #[inline(always)]
    pub fn spi_cr_spi_sto_clr(&self) -> SpiCrSpiStoClrR {
        SpiCrSpiStoClrR::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn spi_cr_spi_txu_clr(&self) -> SpiCrSpiTxuClrR {
        SpiCrSpiTxuClrR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn spi_cr_spi_end_en(&self) -> SpiCrSpiEndEnR {
        SpiCrSpiEndEnR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn spi_cr_spi_txf_en(&self) -> SpiCrSpiTxfEnR {
        SpiCrSpiTxfEnR::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn spi_cr_spi_rxf_en(&self) -> SpiCrSpiRxfEnR {
        SpiCrSpiRxfEnR::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27"]
    #[inline(always)]
    pub fn spi_cr_spi_sto_en(&self) -> SpiCrSpiStoEnR {
        SpiCrSpiStoEnR::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn spi_cr_spi_txu_en(&self) -> SpiCrSpiTxuEnR {
        SpiCrSpiTxuEnR::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29"]
    #[inline(always)]
    pub fn spi_cr_spi_fer_en(&self) -> SpiCrSpiFerEnR {
        SpiCrSpiFerEnR::new(((self.bits >> 29) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn spi_end_int(&mut self) -> SpiEndIntW<'_, InterruptStateSpec> {
        SpiEndIntW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn spi_txf_int(&mut self) -> SpiTxfIntW<'_, InterruptStateSpec> {
        SpiTxfIntW::new(self, 1)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn spi_rxf_int(&mut self) -> SpiRxfIntW<'_, InterruptStateSpec> {
        SpiRxfIntW::new(self, 2)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn spi_sto_int(&mut self) -> SpiStoIntW<'_, InterruptStateSpec> {
        SpiStoIntW::new(self, 3)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn spi_txu_int(&mut self) -> SpiTxuIntW<'_, InterruptStateSpec> {
        SpiTxuIntW::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn spi_fer_int(&mut self) -> SpiFerIntW<'_, InterruptStateSpec> {
        SpiFerIntW::new(self, 5)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn spi_cr_spi_end_mask(&mut self) -> SpiCrSpiEndMaskW<'_, InterruptStateSpec> {
        SpiCrSpiEndMaskW::new(self, 8)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn spi_cr_spi_txf_mask(&mut self) -> SpiCrSpiTxfMaskW<'_, InterruptStateSpec> {
        SpiCrSpiTxfMaskW::new(self, 9)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn spi_cr_spi_rxf_mask(&mut self) -> SpiCrSpiRxfMaskW<'_, InterruptStateSpec> {
        SpiCrSpiRxfMaskW::new(self, 10)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn spi_cr_spi_sto_mask(&mut self) -> SpiCrSpiStoMaskW<'_, InterruptStateSpec> {
        SpiCrSpiStoMaskW::new(self, 11)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn spi_cr_spi_txu_mask(&mut self) -> SpiCrSpiTxuMaskW<'_, InterruptStateSpec> {
        SpiCrSpiTxuMaskW::new(self, 12)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn spi_cr_spi_fer_mask(&mut self) -> SpiCrSpiFerMaskW<'_, InterruptStateSpec> {
        SpiCrSpiFerMaskW::new(self, 13)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn spi_cr_spi_end_clr(&mut self) -> SpiCrSpiEndClrW<'_, InterruptStateSpec> {
        SpiCrSpiEndClrW::new(self, 16)
    }
    #[doc = "Bit 19"]
    #[inline(always)]
    pub fn spi_cr_spi_sto_clr(&mut self) -> SpiCrSpiStoClrW<'_, InterruptStateSpec> {
        SpiCrSpiStoClrW::new(self, 19)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn spi_cr_spi_txu_clr(&mut self) -> SpiCrSpiTxuClrW<'_, InterruptStateSpec> {
        SpiCrSpiTxuClrW::new(self, 20)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn spi_cr_spi_end_en(&mut self) -> SpiCrSpiEndEnW<'_, InterruptStateSpec> {
        SpiCrSpiEndEnW::new(self, 24)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn spi_cr_spi_txf_en(&mut self) -> SpiCrSpiTxfEnW<'_, InterruptStateSpec> {
        SpiCrSpiTxfEnW::new(self, 25)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn spi_cr_spi_rxf_en(&mut self) -> SpiCrSpiRxfEnW<'_, InterruptStateSpec> {
        SpiCrSpiRxfEnW::new(self, 26)
    }
    #[doc = "Bit 27"]
    #[inline(always)]
    pub fn spi_cr_spi_sto_en(&mut self) -> SpiCrSpiStoEnW<'_, InterruptStateSpec> {
        SpiCrSpiStoEnW::new(self, 27)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn spi_cr_spi_txu_en(&mut self) -> SpiCrSpiTxuEnW<'_, InterruptStateSpec> {
        SpiCrSpiTxuEnW::new(self, 28)
    }
    #[doc = "Bit 29"]
    #[inline(always)]
    pub fn spi_cr_spi_fer_en(&mut self) -> SpiCrSpiFerEnW<'_, InterruptStateSpec> {
        SpiCrSpiFerEnW::new(self, 29)
    }
}
#[doc = "Interrupt enables, masks and states\n\nYou can [`read`](crate::Reg::read) this register and get [`interrupt_state::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`interrupt_state::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct InterruptStateSpec;
impl crate::RegisterSpec for InterruptStateSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`interrupt_state::R`](R) reader structure"]
impl crate::Readable for InterruptStateSpec {}
#[doc = "`write(|w| ..)` method takes [`interrupt_state::W`](W) writer structure"]
impl crate::Writable for InterruptStateSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets interrupt_state to value 0"]
impl crate::Resettable for InterruptStateSpec {}
