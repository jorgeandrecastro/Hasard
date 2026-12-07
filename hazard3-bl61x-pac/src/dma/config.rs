#[doc = "Register `config` reader"]
pub type R = crate::R<ConfigSpec>;
#[doc = "Register `config` writer"]
pub type W = crate::W<ConfigSpec>;
#[doc = "Field `function` reader - Enable or disable DMA peripheral"]
pub type FunctionR = crate::BitReader;
#[doc = "Field `function` writer - Enable or disable DMA peripheral"]
pub type FunctionW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `dma_m` reader - "]
pub type DmaMR = crate::BitReader;
#[doc = "Field `dma_m` writer - "]
pub type DmaMW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - Enable or disable DMA peripheral"]
    #[inline(always)]
    pub fn function(&self) -> FunctionR {
        FunctionR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn dma_m(&self) -> DmaMR {
        DmaMR::new(((self.bits >> 1) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Enable or disable DMA peripheral"]
    #[inline(always)]
    pub fn function(&mut self) -> FunctionW<'_, ConfigSpec> {
        FunctionW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn dma_m(&mut self) -> DmaMW<'_, ConfigSpec> {
        DmaMW::new(self, 1)
    }
}
#[doc = "??\n\nYou can [`read`](crate::Reg::read) this register and get [`config::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`config::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ConfigSpec;
impl crate::RegisterSpec for ConfigSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`config::R`](R) reader structure"]
impl crate::Readable for ConfigSpec {}
#[doc = "`write(|w| ..)` method takes [`config::W`](W) writer structure"]
impl crate::Writable for ConfigSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets config to value 0"]
impl crate::Resettable for ConfigSpec {}
