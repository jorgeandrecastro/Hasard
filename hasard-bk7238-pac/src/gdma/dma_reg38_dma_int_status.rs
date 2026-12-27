#[doc = "Register `dma_reg38_dma_int_status` reader"]
pub type R = crate::R<DmaReg38DmaIntStatusSpec>;
#[doc = "Register `dma_reg38_dma_int_status` writer"]
pub type W = crate::W<DmaReg38DmaIntStatusSpec>;
#[doc = "Field `gener_dma_fin_int_status` reader - "]
pub type GenerDmaFinIntStatusR = crate::FieldReader;
#[doc = "Field `gener_dma_fin_int_status` writer - "]
pub type GenerDmaFinIntStatusW<'a, REG> = crate::FieldWriter<'a, REG, 6>;
#[doc = "Field `gener_dma_hfin_int_status` reader - "]
pub type GenerDmaHfinIntStatusR = crate::FieldReader;
#[doc = "Field `gener_dma_hfin_int_status` writer - "]
pub type GenerDmaHfinIntStatusW<'a, REG> = crate::FieldWriter<'a, REG, 6>;
impl R {
    #[doc = "Bits 0:5"]
    #[inline(always)]
    pub fn gener_dma_fin_int_status(&self) -> GenerDmaFinIntStatusR {
        GenerDmaFinIntStatusR::new((self.bits & 0x3f) as u8)
    }
    #[doc = "Bits 8:13"]
    #[inline(always)]
    pub fn gener_dma_hfin_int_status(&self) -> GenerDmaHfinIntStatusR {
        GenerDmaHfinIntStatusR::new(((self.bits >> 8) & 0x3f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:5"]
    #[inline(always)]
    pub fn gener_dma_fin_int_status(&mut self) -> GenerDmaFinIntStatusW<'_, DmaReg38DmaIntStatusSpec> {
        GenerDmaFinIntStatusW::new(self, 0)
    }
    #[doc = "Bits 8:13"]
    #[inline(always)]
    pub fn gener_dma_hfin_int_status(&mut self) -> GenerDmaHfinIntStatusW<'_, DmaReg38DmaIntStatusSpec> {
        GenerDmaHfinIntStatusW::new(self, 8)
    }
}
#[doc = "dma_reg38_dma_int_status register\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_reg38_dma_int_status::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_reg38_dma_int_status::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DmaReg38DmaIntStatusSpec;
impl crate::RegisterSpec for DmaReg38DmaIntStatusSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dma_reg38_dma_int_status::R`](R) reader structure"]
impl crate::Readable for DmaReg38DmaIntStatusSpec {}
#[doc = "`write(|w| ..)` method takes [`dma_reg38_dma_int_status::W`](W) writer structure"]
impl crate::Writable for DmaReg38DmaIntStatusSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets dma_reg38_dma_int_status to value 0"]
impl crate::Resettable for DmaReg38DmaIntStatusSpec {}
