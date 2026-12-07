#[doc = "Register `cpu_mbist` reader"]
pub type R = crate::R<CpuMbistSpec>;
#[doc = "Register `cpu_mbist` writer"]
pub type W = crate::W<CpuMbistSpec>;
#[doc = "Field `cpu_mbist_mode` reader - "]
pub type CpuMbistModeR = crate::BitReader;
#[doc = "Field `cpu_mbist_mode` writer - "]
pub type CpuMbistModeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `irom_mbist_mode` reader - "]
pub type IromMbistModeR = crate::BitReader;
#[doc = "Field `irom_mbist_mode` writer - "]
pub type IromMbistModeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_cpu_mbist_rst_n` reader - "]
pub type RegCpuMbistRstNR = crate::BitReader;
#[doc = "Field `reg_cpu_mbist_rst_n` writer - "]
pub type RegCpuMbistRstNW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `cpu_mbist_done` reader - "]
pub type CpuMbistDoneR = crate::FieldReader;
#[doc = "Field `irom_mbist_done` reader - "]
pub type IromMbistDoneR = crate::BitReader;
#[doc = "Field `cpu_mbist_fail` reader - "]
pub type CpuMbistFailR = crate::FieldReader;
#[doc = "Field `irom_mbist_fail` reader - "]
pub type IromMbistFailR = crate::BitReader;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn cpu_mbist_mode(&self) -> CpuMbistModeR {
        CpuMbistModeR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn irom_mbist_mode(&self) -> IromMbistModeR {
        IromMbistModeR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn reg_cpu_mbist_rst_n(&self) -> RegCpuMbistRstNR {
        RegCpuMbistRstNR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bits 16:21"]
    #[inline(always)]
    pub fn cpu_mbist_done(&self) -> CpuMbistDoneR {
        CpuMbistDoneR::new(((self.bits >> 16) & 0x3f) as u8)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn irom_mbist_done(&self) -> IromMbistDoneR {
        IromMbistDoneR::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bits 24:29"]
    #[inline(always)]
    pub fn cpu_mbist_fail(&self) -> CpuMbistFailR {
        CpuMbistFailR::new(((self.bits >> 24) & 0x3f) as u8)
    }
    #[doc = "Bit 30"]
    #[inline(always)]
    pub fn irom_mbist_fail(&self) -> IromMbistFailR {
        IromMbistFailR::new(((self.bits >> 30) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn cpu_mbist_mode(&mut self) -> CpuMbistModeW<'_, CpuMbistSpec> {
        CpuMbistModeW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn irom_mbist_mode(&mut self) -> IromMbistModeW<'_, CpuMbistSpec> {
        IromMbistModeW::new(self, 1)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn reg_cpu_mbist_rst_n(&mut self) -> RegCpuMbistRstNW<'_, CpuMbistSpec> {
        RegCpuMbistRstNW::new(self, 8)
    }
}
#[doc = "cpu_mbist register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_mbist::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_mbist::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CpuMbistSpec;
impl crate::RegisterSpec for CpuMbistSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cpu_mbist::R`](R) reader structure"]
impl crate::Readable for CpuMbistSpec {}
#[doc = "`write(|w| ..)` method takes [`cpu_mbist::W`](W) writer structure"]
impl crate::Writable for CpuMbistSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets cpu_mbist to value 0"]
impl crate::Resettable for CpuMbistSpec {}
