#[doc = "Register `cgen_cfg0` reader"]
pub type R = crate::R<CgenCfg0Spec>;
#[doc = "Register `cgen_cfg0` writer"]
pub type W = crate::W<CgenCfg0Spec>;
#[doc = "Field `cgen_m_cpu` reader - "]
pub type CgenMCpuR = crate::BitReader;
#[doc = "Field `cgen_m_cpu` writer - "]
pub type CgenMCpuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `cgen_m_sdu` reader - "]
pub type CgenMSduR = crate::BitReader;
#[doc = "Field `cgen_m_sdu` writer - "]
pub type CgenMSduW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `cgen_m_sec` reader - "]
pub type CgenMSecR = crate::BitReader;
#[doc = "Field `cgen_m_sec` writer - "]
pub type CgenMSecW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `cgen_m_dma` reader - "]
pub type CgenMDmaR = crate::BitReader;
#[doc = "Field `cgen_m_dma` writer - "]
pub type CgenMDmaW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `cgen_m_cci` reader - "]
pub type CgenMCciR = crate::BitReader;
#[doc = "Field `cgen_m_cci` writer - "]
pub type CgenMCciW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn cgen_m_cpu(&self) -> CgenMCpuR {
        CgenMCpuR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn cgen_m_sdu(&self) -> CgenMSduR {
        CgenMSduR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn cgen_m_sec(&self) -> CgenMSecR {
        CgenMSecR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn cgen_m_dma(&self) -> CgenMDmaR {
        CgenMDmaR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn cgen_m_cci(&self) -> CgenMCciR {
        CgenMCciR::new(((self.bits >> 4) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn cgen_m_cpu(&mut self) -> CgenMCpuW<'_, CgenCfg0Spec> {
        CgenMCpuW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn cgen_m_sdu(&mut self) -> CgenMSduW<'_, CgenCfg0Spec> {
        CgenMSduW::new(self, 1)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn cgen_m_sec(&mut self) -> CgenMSecW<'_, CgenCfg0Spec> {
        CgenMSecW::new(self, 2)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn cgen_m_dma(&mut self) -> CgenMDmaW<'_, CgenCfg0Spec> {
        CgenMDmaW::new(self, 3)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn cgen_m_cci(&mut self) -> CgenMCciW<'_, CgenCfg0Spec> {
        CgenMCciW::new(self, 4)
    }
}
#[doc = "cgen_m\n\nYou can [`read`](crate::Reg::read) this register and get [`cgen_cfg0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cgen_cfg0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CgenCfg0Spec;
impl crate::RegisterSpec for CgenCfg0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cgen_cfg0::R`](R) reader structure"]
impl crate::Readable for CgenCfg0Spec {}
#[doc = "`write(|w| ..)` method takes [`cgen_cfg0::W`](W) writer structure"]
impl crate::Writable for CgenCfg0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets cgen_cfg0 to value 0x1f"]
impl crate::Resettable for CgenCfg0Spec {
    const RESET_VALUE: u32 = 0x1f;
}
