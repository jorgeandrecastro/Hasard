#[doc = "Register `dma4_reg27_mux_reqs` reader"]
pub type R = crate::R<Dma4Reg27MuxReqsSpec>;
#[doc = "Register `dma4_reg27_mux_reqs` writer"]
pub type W = crate::W<Dma4Reg27MuxReqsSpec>;
#[doc = "Field `gdma_x_src_req` reader - "]
pub type GdmaXSrcReqR = crate::FieldReader;
#[doc = "Field `gdma_x_src_req` writer - "]
pub type GdmaXSrcReqW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `gdma_x_dst_req` reader - "]
pub type GdmaXDstReqR = crate::FieldReader;
#[doc = "Field `gdma_x_dst_req` writer - "]
pub type GdmaXDstReqW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
impl R {
    #[doc = "Bits 0:3"]
    #[inline(always)]
    pub fn gdma_x_src_req(&self) -> GdmaXSrcReqR {
        GdmaXSrcReqR::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:7"]
    #[inline(always)]
    pub fn gdma_x_dst_req(&self) -> GdmaXDstReqR {
        GdmaXDstReqR::new(((self.bits >> 4) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:3"]
    #[inline(always)]
    pub fn gdma_x_src_req(&mut self) -> GdmaXSrcReqW<'_, Dma4Reg27MuxReqsSpec> {
        GdmaXSrcReqW::new(self, 0)
    }
    #[doc = "Bits 4:7"]
    #[inline(always)]
    pub fn gdma_x_dst_req(&mut self) -> GdmaXDstReqW<'_, Dma4Reg27MuxReqsSpec> {
        GdmaXDstReqW::new(self, 4)
    }
}
#[doc = "dma4_reg27_mux_reqs register\n\nYou can [`read`](crate::Reg::read) this register and get [`dma4_reg27_mux_reqs::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma4_reg27_mux_reqs::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Dma4Reg27MuxReqsSpec;
impl crate::RegisterSpec for Dma4Reg27MuxReqsSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dma4_reg27_mux_reqs::R`](R) reader structure"]
impl crate::Readable for Dma4Reg27MuxReqsSpec {}
#[doc = "`write(|w| ..)` method takes [`dma4_reg27_mux_reqs::W`](W) writer structure"]
impl crate::Writable for Dma4Reg27MuxReqsSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets dma4_reg27_mux_reqs to value 0"]
impl crate::Resettable for Dma4Reg27MuxReqsSpec {}
