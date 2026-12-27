#[doc = "Register `reg4_txfifo` reader"]
pub type R = crate::R<Reg4TxfifoSpec>;
#[doc = "Register `reg4_txfifo` writer"]
pub type W = crate::W<Reg4TxfifoSpec>;
#[doc = "Field `spidma_reg4_txfifo` reader - "]
pub type SpidmaReg4TxfifoR = crate::FieldReader<u32>;
#[doc = "Field `spidma_reg4_txfifo` writer - "]
pub type SpidmaReg4TxfifoW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31"]
    #[inline(always)]
    pub fn spidma_reg4_txfifo(&self) -> SpidmaReg4TxfifoR {
        SpidmaReg4TxfifoR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31"]
    #[inline(always)]
    pub fn spidma_reg4_txfifo(&mut self) -> SpidmaReg4TxfifoW<'_, Reg4TxfifoSpec> {
        SpidmaReg4TxfifoW::new(self, 0)
    }
}
#[doc = "reg4_txfifo register\n\nYou can [`read`](crate::Reg::read) this register and get [`reg4_txfifo::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`reg4_txfifo::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Reg4TxfifoSpec;
impl crate::RegisterSpec for Reg4TxfifoSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`reg4_txfifo::R`](R) reader structure"]
impl crate::Readable for Reg4TxfifoSpec {}
#[doc = "`write(|w| ..)` method takes [`reg4_txfifo::W`](W) writer structure"]
impl crate::Writable for Reg4TxfifoSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets reg4_txfifo to value 0"]
impl crate::Resettable for Reg4TxfifoSpec {}
