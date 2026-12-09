#[doc = "Register `dma_top_config` reader"]
pub type R = crate::R<DmaTopConfigSpec>;
#[doc = "Register `dma_top_config` writer"]
pub type W = crate::W<DmaTopConfigSpec>;
#[doc = "Field `dma_e` reader - "]
pub type DmaER = crate::BitReader;
#[doc = "Field `dma_e` writer - "]
pub type DmaEW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `dma_m` reader - "]
pub type DmaMR = crate::BitReader;
#[doc = "Field `dma_m` writer - "]
pub type DmaMW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn dma_e(&self) -> DmaER {
        DmaER::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn dma_m(&self) -> DmaMR {
        DmaMR::new(((self.bits >> 1) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn dma_e(&mut self) -> DmaEW<'_, DmaTopConfigSpec> {
        DmaEW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn dma_m(&mut self) -> DmaMW<'_, DmaTopConfigSpec> {
        DmaMW::new(self, 1)
    }
}
#[doc = "dma_top_config (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_top_config::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_top_config::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DmaTopConfigSpec;
impl crate::RegisterSpec for DmaTopConfigSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dma_top_config::R`](R) reader structure"]
impl crate::Readable for DmaTopConfigSpec {}
#[doc = "`write(|w| ..)` method takes [`dma_top_config::W`](W) writer structure"]
impl crate::Writable for DmaTopConfigSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets dma_top_config to value 0"]
impl crate::Resettable for DmaTopConfigSpec {}
