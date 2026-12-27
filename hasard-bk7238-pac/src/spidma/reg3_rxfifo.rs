#[doc = "Register `reg3_rxfifo` reader"]
pub type R = crate::R<Reg3RxfifoSpec>;
#[doc = "Register `reg3_rxfifo` writer"]
pub type W = crate::W<Reg3RxfifoSpec>;
#[doc = "Field `spidma_reg3_rxfifo` reader - "]
pub type SpidmaReg3RxfifoR = crate::FieldReader<u32>;
#[doc = "Field `spidma_reg3_rxfifo` writer - "]
pub type SpidmaReg3RxfifoW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31"]
    #[inline(always)]
    pub fn spidma_reg3_rxfifo(&self) -> SpidmaReg3RxfifoR {
        SpidmaReg3RxfifoR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31"]
    #[inline(always)]
    pub fn spidma_reg3_rxfifo(&mut self) -> SpidmaReg3RxfifoW<'_, Reg3RxfifoSpec> {
        SpidmaReg3RxfifoW::new(self, 0)
    }
}
#[doc = "reg3_rxfifo register\n\nYou can [`read`](crate::Reg::read) this register and get [`reg3_rxfifo::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`reg3_rxfifo::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Reg3RxfifoSpec;
impl crate::RegisterSpec for Reg3RxfifoSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`reg3_rxfifo::R`](R) reader structure"]
impl crate::Readable for Reg3RxfifoSpec {}
#[doc = "`write(|w| ..)` method takes [`reg3_rxfifo::W`](W) writer structure"]
impl crate::Writable for Reg3RxfifoSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets reg3_rxfifo to value 0"]
impl crate::Resettable for Reg3RxfifoSpec {}
