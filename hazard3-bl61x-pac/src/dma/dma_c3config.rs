#[doc = "Register `dma_c3config` reader"]
pub type R = crate::R<DmaC3configSpec>;
#[doc = "Register `dma_c3config` writer"]
pub type W = crate::W<DmaC3configSpec>;
#[doc = "Field `dma_e` reader - "]
pub type DmaER = crate::BitReader;
#[doc = "Field `dma_e` writer - "]
pub type DmaEW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `dma_srcperipheral` reader - "]
pub type DmaSrcperipheralR = crate::FieldReader;
#[doc = "Field `dma_srcperipheral` writer - "]
pub type DmaSrcperipheralW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Field `dma_dstperipheral` reader - "]
pub type DmaDstperipheralR = crate::FieldReader;
#[doc = "Field `dma_dstperipheral` writer - "]
pub type DmaDstperipheralW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Field `dma_flowcntrl` reader - "]
pub type DmaFlowcntrlR = crate::FieldReader;
#[doc = "Field `dma_flowcntrl` writer - "]
pub type DmaFlowcntrlW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `dma_ie` reader - "]
pub type DmaIeR = crate::BitReader;
#[doc = "Field `dma_ie` writer - "]
pub type DmaIeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `dma_itc` reader - "]
pub type DmaItcR = crate::BitReader;
#[doc = "Field `dma_itc` writer - "]
pub type DmaItcW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `dma_l` reader - "]
pub type DmaLR = crate::BitReader;
#[doc = "Field `dma_l` writer - "]
pub type DmaLW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `dma_a` reader - "]
pub type DmaAR = crate::BitReader;
#[doc = "Field `dma_a` writer - "]
pub type DmaAW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `dma_h` reader - "]
pub type DmaHR = crate::BitReader;
#[doc = "Field `dma_h` writer - "]
pub type DmaHW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `dma_llicounter` reader - "]
pub type DmaLlicounterR = crate::FieldReader<u16>;
#[doc = "Field `dma_llicounter` writer - "]
pub type DmaLlicounterW<'a, REG> = crate::FieldWriter<'a, REG, 10, u16>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn dma_e(&self) -> DmaER {
        DmaER::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:5"]
    #[inline(always)]
    pub fn dma_srcperipheral(&self) -> DmaSrcperipheralR {
        DmaSrcperipheralR::new(((self.bits >> 1) & 0x1f) as u8)
    }
    #[doc = "Bits 6:10"]
    #[inline(always)]
    pub fn dma_dstperipheral(&self) -> DmaDstperipheralR {
        DmaDstperipheralR::new(((self.bits >> 6) & 0x1f) as u8)
    }
    #[doc = "Bits 11:13"]
    #[inline(always)]
    pub fn dma_flowcntrl(&self) -> DmaFlowcntrlR {
        DmaFlowcntrlR::new(((self.bits >> 11) & 7) as u8)
    }
    #[doc = "Bit 14"]
    #[inline(always)]
    pub fn dma_ie(&self) -> DmaIeR {
        DmaIeR::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn dma_itc(&self) -> DmaItcR {
        DmaItcR::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn dma_l(&self) -> DmaLR {
        DmaLR::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn dma_a(&self) -> DmaAR {
        DmaAR::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18"]
    #[inline(always)]
    pub fn dma_h(&self) -> DmaHR {
        DmaHR::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bits 20:29"]
    #[inline(always)]
    pub fn dma_llicounter(&self) -> DmaLlicounterR {
        DmaLlicounterR::new(((self.bits >> 20) & 0x03ff) as u16)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn dma_e(&mut self) -> DmaEW<'_, DmaC3configSpec> {
        DmaEW::new(self, 0)
    }
    #[doc = "Bits 1:5"]
    #[inline(always)]
    pub fn dma_srcperipheral(&mut self) -> DmaSrcperipheralW<'_, DmaC3configSpec> {
        DmaSrcperipheralW::new(self, 1)
    }
    #[doc = "Bits 6:10"]
    #[inline(always)]
    pub fn dma_dstperipheral(&mut self) -> DmaDstperipheralW<'_, DmaC3configSpec> {
        DmaDstperipheralW::new(self, 6)
    }
    #[doc = "Bits 11:13"]
    #[inline(always)]
    pub fn dma_flowcntrl(&mut self) -> DmaFlowcntrlW<'_, DmaC3configSpec> {
        DmaFlowcntrlW::new(self, 11)
    }
    #[doc = "Bit 14"]
    #[inline(always)]
    pub fn dma_ie(&mut self) -> DmaIeW<'_, DmaC3configSpec> {
        DmaIeW::new(self, 14)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn dma_itc(&mut self) -> DmaItcW<'_, DmaC3configSpec> {
        DmaItcW::new(self, 15)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn dma_l(&mut self) -> DmaLW<'_, DmaC3configSpec> {
        DmaLW::new(self, 16)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn dma_a(&mut self) -> DmaAW<'_, DmaC3configSpec> {
        DmaAW::new(self, 17)
    }
    #[doc = "Bit 18"]
    #[inline(always)]
    pub fn dma_h(&mut self) -> DmaHW<'_, DmaC3configSpec> {
        DmaHW::new(self, 18)
    }
    #[doc = "Bits 20:29"]
    #[inline(always)]
    pub fn dma_llicounter(&mut self) -> DmaLlicounterW<'_, DmaC3configSpec> {
        DmaLlicounterW::new(self, 20)
    }
}
#[doc = "DMA channel 3 configuration (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`dma_c3config::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dma_c3config::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DmaC3configSpec;
impl crate::RegisterSpec for DmaC3configSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dma_c3config::R`](R) reader structure"]
impl crate::Readable for DmaC3configSpec {}
#[doc = "`write(|w| ..)` method takes [`dma_c3config::W`](W) writer structure"]
impl crate::Writable for DmaC3configSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets dma_c3config to value 0"]
impl crate::Resettable for DmaC3configSpec {}
