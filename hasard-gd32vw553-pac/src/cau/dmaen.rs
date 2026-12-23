#[doc = "Register `dmaen` reader"]
pub type R = crate::R<DmaenSpec>;
#[doc = "Register `dmaen` writer"]
pub type W = crate::W<DmaenSpec>;
#[doc = "Field `dmaien` reader - < IN FIFO DMA enable"]
pub type DmaienR = crate::BitReader;
#[doc = "Field `dmaien` writer - < IN FIFO DMA enable"]
pub type DmaienW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `dmaoen` reader - < OUT FIFO DMA enable"]
pub type DmaoenR = crate::BitReader;
#[doc = "Field `dmaoen` writer - < OUT FIFO DMA enable"]
pub type DmaoenW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - < IN FIFO DMA enable"]
    #[inline(always)]
    pub fn dmaien(&self) -> DmaienR {
        DmaienR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - < OUT FIFO DMA enable"]
    #[inline(always)]
    pub fn dmaoen(&self) -> DmaoenR {
        DmaoenR::new(((self.bits >> 1) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - < IN FIFO DMA enable"]
    #[inline(always)]
    pub fn dmaien(&mut self) -> DmaienW<'_, DmaenSpec> {
        DmaienW::new(self, 0)
    }
    #[doc = "Bit 1 - < OUT FIFO DMA enable"]
    #[inline(always)]
    pub fn dmaoen(&mut self) -> DmaoenW<'_, DmaenSpec> {
        DmaoenW::new(self, 1)
    }
}
#[doc = "< DMA enable register\n\nYou can [`read`](crate::Reg::read) this register and get [`dmaen::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dmaen::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DmaenSpec;
impl crate::RegisterSpec for DmaenSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dmaen::R`](R) reader structure"]
impl crate::Readable for DmaenSpec {}
#[doc = "`write(|w| ..)` method takes [`dmaen::W`](W) writer structure"]
impl crate::Writable for DmaenSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets dmaen to value 0"]
impl crate::Resettable for DmaenSpec {}
