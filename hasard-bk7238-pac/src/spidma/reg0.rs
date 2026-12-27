#[doc = "Register `reg0` reader"]
pub type R = crate::R<Reg0Spec>;
#[doc = "Register `reg0` writer"]
pub type W = crate::W<Reg0Spec>;
#[doc = "Field `spidma_reg0_spi_en` reader - "]
pub type SpidmaReg0SpiEnR = crate::BitReader;
#[doc = "Field `spidma_reg0_spi_en` writer - "]
pub type SpidmaReg0SpiEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `spidma_reg0_sck_inv` reader - "]
pub type SpidmaReg0SckInvR = crate::BitReader;
#[doc = "Field `spidma_reg0_sck_inv` writer - "]
pub type SpidmaReg0SckInvW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `spidma_reg0_lsb_first` reader - "]
pub type SpidmaReg0LsbFirstR = crate::BitReader;
#[doc = "Field `spidma_reg0_lsb_first` writer - "]
pub type SpidmaReg0LsbFirstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `spidma_reg0_wire3_en` reader - "]
pub type SpidmaReg0Wire3EnR = crate::BitReader;
#[doc = "Field `spidma_reg0_wire3_en` writer - "]
pub type SpidmaReg0Wire3EnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `spidma_reg0_timeout_inten` reader - "]
pub type SpidmaReg0TimeoutIntenR = crate::BitReader;
#[doc = "Field `spidma_reg0_timeout_inten` writer - "]
pub type SpidmaReg0TimeoutIntenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `spidma_reg0_tx_finish_inten` reader - "]
pub type SpidmaReg0TxFinishIntenR = crate::BitReader;
#[doc = "Field `spidma_reg0_tx_finish_inten` writer - "]
pub type SpidmaReg0TxFinishIntenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `spidma_reg0_rxen` reader - "]
pub type SpidmaReg0RxenR = crate::BitReader;
#[doc = "Field `spidma_reg0_rxen` writer - "]
pub type SpidmaReg0RxenW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn spidma_reg0_spi_en(&self) -> SpidmaReg0SpiEnR {
        SpidmaReg0SpiEnR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn spidma_reg0_sck_inv(&self) -> SpidmaReg0SckInvR {
        SpidmaReg0SckInvR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn spidma_reg0_lsb_first(&self) -> SpidmaReg0LsbFirstR {
        SpidmaReg0LsbFirstR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn spidma_reg0_wire3_en(&self) -> SpidmaReg0Wire3EnR {
        SpidmaReg0Wire3EnR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn spidma_reg0_timeout_inten(&self) -> SpidmaReg0TimeoutIntenR {
        SpidmaReg0TimeoutIntenR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn spidma_reg0_tx_finish_inten(&self) -> SpidmaReg0TxFinishIntenR {
        SpidmaReg0TxFinishIntenR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn spidma_reg0_rxen(&self) -> SpidmaReg0RxenR {
        SpidmaReg0RxenR::new(((self.bits >> 6) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn spidma_reg0_spi_en(&mut self) -> SpidmaReg0SpiEnW<'_, Reg0Spec> {
        SpidmaReg0SpiEnW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn spidma_reg0_sck_inv(&mut self) -> SpidmaReg0SckInvW<'_, Reg0Spec> {
        SpidmaReg0SckInvW::new(self, 1)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn spidma_reg0_lsb_first(&mut self) -> SpidmaReg0LsbFirstW<'_, Reg0Spec> {
        SpidmaReg0LsbFirstW::new(self, 2)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn spidma_reg0_wire3_en(&mut self) -> SpidmaReg0Wire3EnW<'_, Reg0Spec> {
        SpidmaReg0Wire3EnW::new(self, 3)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn spidma_reg0_timeout_inten(&mut self) -> SpidmaReg0TimeoutIntenW<'_, Reg0Spec> {
        SpidmaReg0TimeoutIntenW::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn spidma_reg0_tx_finish_inten(&mut self) -> SpidmaReg0TxFinishIntenW<'_, Reg0Spec> {
        SpidmaReg0TxFinishIntenW::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn spidma_reg0_rxen(&mut self) -> SpidmaReg0RxenW<'_, Reg0Spec> {
        SpidmaReg0RxenW::new(self, 6)
    }
}
#[doc = "reg0 register\n\nYou can [`read`](crate::Reg::read) this register and get [`reg0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`reg0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Reg0Spec;
impl crate::RegisterSpec for Reg0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`reg0::R`](R) reader structure"]
impl crate::Readable for Reg0Spec {}
#[doc = "`write(|w| ..)` method takes [`reg0::W`](W) writer structure"]
impl crate::Writable for Reg0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets reg0 to value 0"]
impl crate::Resettable for Reg0Spec {}
