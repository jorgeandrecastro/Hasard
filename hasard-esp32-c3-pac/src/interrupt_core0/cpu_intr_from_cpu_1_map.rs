#[doc = "Register `CPU_INTR_FROM_CPU_1_MAP` reader"]
pub type R = crate::R<CpuIntrFromCpu1MapSpec>;
#[doc = "Register `CPU_INTR_FROM_CPU_1_MAP` writer"]
pub type W = crate::W<CpuIntrFromCpu1MapSpec>;
#[doc = "Field `CPU_INTR_FROM_CPU_1_MAP` reader - reg_core0_cpu_intr_from_cpu_1_map"]
pub type CpuIntrFromCpu1MapR = crate::FieldReader;
#[doc = "Field `CPU_INTR_FROM_CPU_1_MAP` writer - reg_core0_cpu_intr_from_cpu_1_map"]
pub type CpuIntrFromCpu1MapW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
impl R {
    #[doc = "Bits 0:4 - reg_core0_cpu_intr_from_cpu_1_map"]
    #[inline(always)]
    pub fn cpu_intr_from_cpu_1_map(&self) -> CpuIntrFromCpu1MapR {
        CpuIntrFromCpu1MapR::new((self.bits & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:4 - reg_core0_cpu_intr_from_cpu_1_map"]
    #[inline(always)]
    pub fn cpu_intr_from_cpu_1_map(&mut self) -> CpuIntrFromCpu1MapW<'_, CpuIntrFromCpu1MapSpec> {
        CpuIntrFromCpu1MapW::new(self, 0)
    }
}
#[doc = "cpu from cpu 0 intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_intr_from_cpu_1_map::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_intr_from_cpu_1_map::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CpuIntrFromCpu1MapSpec;
impl crate::RegisterSpec for CpuIntrFromCpu1MapSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cpu_intr_from_cpu_1_map::R`](R) reader structure"]
impl crate::Readable for CpuIntrFromCpu1MapSpec {}
#[doc = "`write(|w| ..)` method takes [`cpu_intr_from_cpu_1_map::W`](W) writer structure"]
impl crate::Writable for CpuIntrFromCpu1MapSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CPU_INTR_FROM_CPU_1_MAP to value 0"]
impl crate::Resettable for CpuIntrFromCpu1MapSpec {}
