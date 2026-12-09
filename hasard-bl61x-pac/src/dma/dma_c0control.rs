#[doc = "Register `dma_c0control` reader"]
pub type R = crate::R<DmaC0controlSpec>;
#[doc = "Register `dma_c0control` writer"]
pub type W = crate::W<DmaC0controlSpec>;
#[doc = "Field `dma_transfersize` reader - "]
pub type DmaTransfersizeR = crate::FieldReader<u16>;
#[doc = "Field `dma_transfersize` writer - "]
pub type DmaTransfersizeW<'a, REG> = crate::FieldWriter<'a, REG, 12, u16>;
#[doc = "Field `dma_sbsize` reader - "]
pub type DmaSbsizeR = crate::FieldReader;
#[doc = "Field `dma_sbsize` writer - "]
pub type DmaSbsizeW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `dma_dst_min_mode` reader - "]
pub type DmaDstMinModeR = crate::BitReader;
#[doc = "Field `dma_dst_min_mode` writer - "]
pub type DmaDstMinModeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `dma_dbsize` reader - "]
pub type DmaDbsizeR = crate::FieldReader;
#[doc = "Field `dma_dbsize` writer - "]
pub type DmaDbsizeW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `dma_dst_add_mode` reader - "]
pub type DmaDstAddModeR = crate::BitReader;
#[doc = "Field `dma_dst_add_mode` writer - "]
pub type DmaDstAddModeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `dma_swidth` reader - "]
pub type DmaSwidthR = crate::FieldReader;
#[doc = "Field `dma_swidth` writer - "]
pub type DmaSwidthW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `dma_dwidth` reader - "]
pub type DmaDwidthR = crate::FieldReader;
#[doc = "Field `dma_dwidth` writer - "]
pub type DmaDwidthW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `dma_fix_cnt` reader - "]
pub type DmaFixCntR = crate::FieldReader;
#[doc = "Field `dma_fix_cnt` writer - "]
pub type DmaFixCntW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `dma_si` reader - "]
pub type DmaSiR = crate::BitReader;
#[doc = "Field `dma_si` writer - "]
pub type DmaSiW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `dma_di` reader - "]
pub type DmaDiR = crate::BitReader;
#[doc = "Field `dma_di` writer - "]
pub type DmaDiW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `dma_prot` reader - "]
pub type DmaProtR = crate::FieldReader;
#[doc = "Field `dma_prot` writer - "]
pub type DmaProtW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `dma_i` reader - "]
pub type DmaIR = crate::BitReader;
#[doc = "Field `dma_i` writer - "]
pub type DmaIW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:11"]
    #[inline(always)]
    pub fn dma_transfersize(&self) -> DmaTransfersizeR {
        DmaTransfersizeR::new((self.bits & 0x0fff) as u16)
    }
    #[doc = "Bits 12:13"]
    #[inline(always)]
    pub fn dma_sbsize(&self) -> DmaSbsizeR {
        DmaSbsizeR::new(((self.bits >> 12) & 3) as u8)
    }
    #[doc = "Bit 14"]
    #[inline(always)]
    pub fn dma_dst_min_mode(&self) -> DmaDstMinModeR {
        DmaDstMinModeR::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bits 15:16"]
    #[inline(always)]
    pub fn dma_dbsize(&self) -> DmaDbsizeR {
        DmaDbsizeR::new(((self.bits >> 15) & 3) as u8)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn dma_dst_add_mode(&self) -> DmaDstAddModeR {
        DmaDstAddModeR::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bits 18:19"]
    #[inline(always)]
    pub fn dma_swidth(&self) -> DmaSwidthR {
        DmaSwidthR::new(((self.bits >> 18) & 3) as u8)
    }
    #[doc = "Bits 21:22"]
    #[inline(always)]
    pub fn dma_dwidth(&self) -> DmaDwidthR {
        DmaDwidthR::new(((self.bits >> 21) & 3) as u8)
    }
    #[doc = "Bits 23:25"]
    #[inline(always)]
    pub fn dma_fix_cnt(&self) -> DmaFixCntR {
        DmaFixCntR::new(((self.bits >> 23) & 7) as u8)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn dma_si(&self) -> DmaSiR {
        DmaSiR::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27"]
    #[inline(always)]
    pub fn dma_di(&self) -> DmaDiR {
        DmaDiR::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bits 28:30"]
    #[inline(always)]
    pub fn dma_prot(&self) -> DmaProtR {
        DmaProtR::new(((self.bits >> 28) & 7) as u8)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn dma_i(&self) -> DmaIR {
        DmaIR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:11"]
    #[inline(always)]
    pub fn dma_transfersize(&mut self) -> DmaTransfersizeW<'_, DmaC0controlSpec> {
        DmaTransfersizeW::new(self, 0)
    }
    #[doc = "Bits 12:13"]
    #[inline(always)]
    pub fn dma_sbsize(&mut self) -> DmaSbsizeW<'_, DmaC0controlSpec> {
        DmaSbsizeW::new(self, 12)
    }
    #[doc = "Bit 14"]
    #[inline(always)]
    pub fn dma_dst_min_mode(&mut self) -> DmaDstMinModeW<'_, DmaC0controlSpec> {
        DmaDstMinModeW::new(self, 14)
    }
    #[doc = "Bits 15:16"]
    #[inline(always)]
    pub fn dma_dbsize(&mut self) -> DmaDbsizeW<'_, DmaC0controlSpec> {
        DmaDbsizeW::new(self, 15)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn dma_dst_add_mode(&mut self) -> DmaDstAddModeW<'_, DmaC0controlSpec> {
        DmaDstAddModeW::new(self, 17)
    }
    #[doc = "Bits 18:19"]
    #[inline(always)]
    pub fn dma_swidth(&mut self) -> DmaSwidthW<'_, DmaC0controlSpec> {
        DmaSwidthW::new(self, 18)
    }
    #[doc = "Bits 21:22"]
    #[inline(always)]
    pub fn dma_dwidth(&mut self) -> DmaDwidthW<'_, DmaC0controlSpec> {
        DmaDwidthW::new(self, 21)
    }
    #[doc = "Bits 23:25"]
    #[inline(always)]
    pub fn dma_fix_cnt(&mut self) -> DmaFixCntW<'_, DmaC0controlSpec> {
        DmaFixCntW::new(self, 23)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn dma_si(&mut self) -> DmaSiW<'_, DmaC0controlSpec> {
        DmaSiW::new(self, 26)
    }
    #[doc = "Bit 27"]
    #[inline(always)]
    pub fn dma_di(&mut self) -> DmaDiW<'_, DmaC0controlSpec> {
        DmaDiW::new(self, 27)
    }
    #[doc = "Bits 28:30"]
    #[inline(always)]
    pub fn dma_prot(&mut self) -> DmaProtW<'_, DmaC0controlSpec> {
        DmaProtW::new(self, 28)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn dma_i(&mut self) -> DmaIW<'_, DmaC0controlSpec> {
        DmaIW::new(self, 31)
    }
}
#[doc = "DMA channel 0 control (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_c0control::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_c0control::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DmaC0controlSpec;
impl crate::RegisterSpec for DmaC0controlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dma_c0control::R`](R) reader structure"]
impl crate::Readable for DmaC0controlSpec {}
#[doc = "`write(|w| ..)` method takes [`dma_c0control::W`](W) writer structure"]
impl crate::Writable for DmaC0controlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets dma_c0control to value 0"]
impl crate::Resettable for DmaC0controlSpec {}
