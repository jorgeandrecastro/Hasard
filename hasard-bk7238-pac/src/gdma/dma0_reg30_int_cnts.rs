#[doc = "Register `dma0_reg30_int_cnts` reader"]
pub type R = crate::R<Dma0Reg30IntCntsSpec>;
#[doc = "Register `dma0_reg30_int_cnts` writer"]
pub type W = crate::W<Dma0Reg30IntCntsSpec>;
#[doc = "Field `gdma_x_remain_len` reader - "]
pub type GdmaXRemainLenR = crate::FieldReader<u32>;
#[doc = "Field `gdma_x_remain_len` writer - "]
pub type GdmaXRemainLenW<'a, REG> = crate::FieldWriter<'a, REG, 17, u32>;
#[doc = "Field `gdma_x_fin_cnt` reader - "]
pub type GdmaXFinCntR = crate::FieldReader;
#[doc = "Field `gdma_x_fin_cnt` writer - "]
pub type GdmaXFinCntW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `gdma_x_hfin_cnt` reader - "]
pub type GdmaXHfinCntR = crate::FieldReader;
#[doc = "Field `gdma_x_hfin_cnt` writer - "]
pub type GdmaXHfinCntW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
impl R {
    #[doc = "Bits 0:16"]
    #[inline(always)]
    pub fn gdma_x_remain_len(&self) -> GdmaXRemainLenR {
        GdmaXRemainLenR::new(self.bits & 0x0001_ffff)
    }
    #[doc = "Bits 24:27"]
    #[inline(always)]
    pub fn gdma_x_fin_cnt(&self) -> GdmaXFinCntR {
        GdmaXFinCntR::new(((self.bits >> 24) & 0x0f) as u8)
    }
    #[doc = "Bits 28:31"]
    #[inline(always)]
    pub fn gdma_x_hfin_cnt(&self) -> GdmaXHfinCntR {
        GdmaXHfinCntR::new(((self.bits >> 28) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:16"]
    #[inline(always)]
    pub fn gdma_x_remain_len(&mut self) -> GdmaXRemainLenW<'_, Dma0Reg30IntCntsSpec> {
        GdmaXRemainLenW::new(self, 0)
    }
    #[doc = "Bits 24:27"]
    #[inline(always)]
    pub fn gdma_x_fin_cnt(&mut self) -> GdmaXFinCntW<'_, Dma0Reg30IntCntsSpec> {
        GdmaXFinCntW::new(self, 24)
    }
    #[doc = "Bits 28:31"]
    #[inline(always)]
    pub fn gdma_x_hfin_cnt(&mut self) -> GdmaXHfinCntW<'_, Dma0Reg30IntCntsSpec> {
        GdmaXHfinCntW::new(self, 28)
    }
}
#[doc = "dma0_reg30_int_cnts register\n\nYou can [`read`](crate::Reg::read) this register and get [`dma0_reg30_int_cnts::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma0_reg30_int_cnts::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Dma0Reg30IntCntsSpec;
impl crate::RegisterSpec for Dma0Reg30IntCntsSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dma0_reg30_int_cnts::R`](R) reader structure"]
impl crate::Readable for Dma0Reg30IntCntsSpec {}
#[doc = "`write(|w| ..)` method takes [`dma0_reg30_int_cnts::W`](W) writer structure"]
impl crate::Writable for Dma0Reg30IntCntsSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets dma0_reg30_int_cnts to value 0"]
impl crate::Resettable for Dma0Reg30IntCntsSpec {}
