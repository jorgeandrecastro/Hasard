#[doc = "Register `dma5_reg28_conf` reader"]
pub type R = crate::R<Dma5Reg28ConfSpec>;
#[doc = "Register `dma5_reg28_conf` writer"]
pub type W = crate::W<Dma5Reg28ConfSpec>;
#[doc = "Field `gdma_x_dma_en` reader - "]
pub type GdmaXDmaEnR = crate::BitReader;
#[doc = "Field `gdma_x_dma_en` writer - "]
pub type GdmaXDmaEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `gdma_x_fin_inten` reader - "]
pub type GdmaXFinIntenR = crate::BitReader;
#[doc = "Field `gdma_x_fin_inten` writer - "]
pub type GdmaXFinIntenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `gdma_x_hfin_inten` reader - "]
pub type GdmaXHfinIntenR = crate::BitReader;
#[doc = "Field `gdma_x_hfin_inten` writer - "]
pub type GdmaXHfinIntenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `gdma_x_repeat_mode` reader - "]
pub type GdmaXRepeatModeR = crate::BitReader;
#[doc = "Field `gdma_x_repeat_mode` writer - "]
pub type GdmaXRepeatModeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `gdma_x_srcdata_width` reader - "]
pub type GdmaXSrcdataWidthR = crate::FieldReader;
#[doc = "Field `gdma_x_srcdata_width` writer - "]
pub type GdmaXSrcdataWidthW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `gdma_x_dstdata_width` reader - "]
pub type GdmaXDstdataWidthR = crate::FieldReader;
#[doc = "Field `gdma_x_dstdata_width` writer - "]
pub type GdmaXDstdataWidthW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `gdma_x_srcaddr_inc` reader - "]
pub type GdmaXSrcaddrIncR = crate::BitReader;
#[doc = "Field `gdma_x_srcaddr_inc` writer - "]
pub type GdmaXSrcaddrIncW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `gdma_x_dstaddr_inc` reader - "]
pub type GdmaXDstaddrIncR = crate::BitReader;
#[doc = "Field `gdma_x_dstaddr_inc` writer - "]
pub type GdmaXDstaddrIncW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `gdma_x_srcaddr_loop` reader - "]
pub type GdmaXSrcaddrLoopR = crate::BitReader;
#[doc = "Field `gdma_x_srcaddr_loop` writer - "]
pub type GdmaXSrcaddrLoopW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `gdma_x_dstaddr_loop` reader - "]
pub type GdmaXDstaddrLoopR = crate::BitReader;
#[doc = "Field `gdma_x_dstaddr_loop` writer - "]
pub type GdmaXDstaddrLoopW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `gdma_x_chnl_prio` reader - "]
pub type GdmaXChnlPrioR = crate::FieldReader;
#[doc = "Field `gdma_x_chnl_prio` writer - "]
pub type GdmaXChnlPrioW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `gdma_x_trans_len` reader - "]
pub type GdmaXTransLenR = crate::FieldReader<u16>;
#[doc = "Field `gdma_x_trans_len` writer - "]
pub type GdmaXTransLenW<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn gdma_x_dma_en(&self) -> GdmaXDmaEnR {
        GdmaXDmaEnR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn gdma_x_fin_inten(&self) -> GdmaXFinIntenR {
        GdmaXFinIntenR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn gdma_x_hfin_inten(&self) -> GdmaXHfinIntenR {
        GdmaXHfinIntenR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn gdma_x_repeat_mode(&self) -> GdmaXRepeatModeR {
        GdmaXRepeatModeR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bits 4:5"]
    #[inline(always)]
    pub fn gdma_x_srcdata_width(&self) -> GdmaXSrcdataWidthR {
        GdmaXSrcdataWidthR::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bits 6:7"]
    #[inline(always)]
    pub fn gdma_x_dstdata_width(&self) -> GdmaXDstdataWidthR {
        GdmaXDstdataWidthR::new(((self.bits >> 6) & 3) as u8)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn gdma_x_srcaddr_inc(&self) -> GdmaXSrcaddrIncR {
        GdmaXSrcaddrIncR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn gdma_x_dstaddr_inc(&self) -> GdmaXDstaddrIncR {
        GdmaXDstaddrIncR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn gdma_x_srcaddr_loop(&self) -> GdmaXSrcaddrLoopR {
        GdmaXSrcaddrLoopR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn gdma_x_dstaddr_loop(&self) -> GdmaXDstaddrLoopR {
        GdmaXDstaddrLoopR::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bits 12:13"]
    #[inline(always)]
    pub fn gdma_x_chnl_prio(&self) -> GdmaXChnlPrioR {
        GdmaXChnlPrioR::new(((self.bits >> 12) & 3) as u8)
    }
    #[doc = "Bits 16:31"]
    #[inline(always)]
    pub fn gdma_x_trans_len(&self) -> GdmaXTransLenR {
        GdmaXTransLenR::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn gdma_x_dma_en(&mut self) -> GdmaXDmaEnW<'_, Dma5Reg28ConfSpec> {
        GdmaXDmaEnW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn gdma_x_fin_inten(&mut self) -> GdmaXFinIntenW<'_, Dma5Reg28ConfSpec> {
        GdmaXFinIntenW::new(self, 1)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn gdma_x_hfin_inten(&mut self) -> GdmaXHfinIntenW<'_, Dma5Reg28ConfSpec> {
        GdmaXHfinIntenW::new(self, 2)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn gdma_x_repeat_mode(&mut self) -> GdmaXRepeatModeW<'_, Dma5Reg28ConfSpec> {
        GdmaXRepeatModeW::new(self, 3)
    }
    #[doc = "Bits 4:5"]
    #[inline(always)]
    pub fn gdma_x_srcdata_width(&mut self) -> GdmaXSrcdataWidthW<'_, Dma5Reg28ConfSpec> {
        GdmaXSrcdataWidthW::new(self, 4)
    }
    #[doc = "Bits 6:7"]
    #[inline(always)]
    pub fn gdma_x_dstdata_width(&mut self) -> GdmaXDstdataWidthW<'_, Dma5Reg28ConfSpec> {
        GdmaXDstdataWidthW::new(self, 6)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn gdma_x_srcaddr_inc(&mut self) -> GdmaXSrcaddrIncW<'_, Dma5Reg28ConfSpec> {
        GdmaXSrcaddrIncW::new(self, 8)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn gdma_x_dstaddr_inc(&mut self) -> GdmaXDstaddrIncW<'_, Dma5Reg28ConfSpec> {
        GdmaXDstaddrIncW::new(self, 9)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn gdma_x_srcaddr_loop(&mut self) -> GdmaXSrcaddrLoopW<'_, Dma5Reg28ConfSpec> {
        GdmaXSrcaddrLoopW::new(self, 10)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn gdma_x_dstaddr_loop(&mut self) -> GdmaXDstaddrLoopW<'_, Dma5Reg28ConfSpec> {
        GdmaXDstaddrLoopW::new(self, 11)
    }
    #[doc = "Bits 12:13"]
    #[inline(always)]
    pub fn gdma_x_chnl_prio(&mut self) -> GdmaXChnlPrioW<'_, Dma5Reg28ConfSpec> {
        GdmaXChnlPrioW::new(self, 12)
    }
    #[doc = "Bits 16:31"]
    #[inline(always)]
    pub fn gdma_x_trans_len(&mut self) -> GdmaXTransLenW<'_, Dma5Reg28ConfSpec> {
        GdmaXTransLenW::new(self, 16)
    }
}
#[doc = "dma5_reg28_conf register\n\nYou can [`read`](crate::Reg::read) this register and get [`dma5_reg28_conf::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma5_reg28_conf::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Dma5Reg28ConfSpec;
impl crate::RegisterSpec for Dma5Reg28ConfSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dma5_reg28_conf::R`](R) reader structure"]
impl crate::Readable for Dma5Reg28ConfSpec {}
#[doc = "`write(|w| ..)` method takes [`dma5_reg28_conf::W`](W) writer structure"]
impl crate::Writable for Dma5Reg28ConfSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets dma5_reg28_conf to value 0"]
impl crate::Resettable for Dma5Reg28ConfSpec {}
