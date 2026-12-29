#[doc = "Register `CPU_INTR_FROM_CPU_2_MAP` reader"]
pub type R = crate::R<CpuIntrFromCpu2MapSpec>;
#[doc = "Register `CPU_INTR_FROM_CPU_2_MAP` writer"]
pub type W = crate::W<CpuIntrFromCpu2MapSpec>;
#[doc = "Field `CPU_INTR_FROM_CPU_2_MAP` reader - reg_core0_cpu_intr_from_cpu_2_map"]
pub type CpuIntrFromCpu2MapR = crate::FieldReader;
#[doc = "Field `CPU_INTR_FROM_CPU_2_MAP` writer - reg_core0_cpu_intr_from_cpu_2_map"]
pub type CpuIntrFromCpu2MapW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
impl R {
    #[doc = "Bits 0:4 - reg_core0_cpu_intr_from_cpu_2_map"]
    #[inline(always)]
    pub fn cpu_intr_from_cpu_2_map(&self) -> CpuIntrFromCpu2MapR {
        CpuIntrFromCpu2MapR::new((self.bits & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:4 - reg_core0_cpu_intr_from_cpu_2_map"]
    #[inline(always)]
    pub fn cpu_intr_from_cpu_2_map(&mut self) -> CpuIntrFromCpu2MapW<'_, CpuIntrFromCpu2MapSpec> {
        CpuIntrFromCpu2MapW::new(self, 0)
    }
}
#[doc = "cpu from cpu 1 intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_intr_from_cpu_2_map::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_intr_from_cpu_2_map::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CpuIntrFromCpu2MapSpec;
impl crate::RegisterSpec for CpuIntrFromCpu2MapSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cpu_intr_from_cpu_2_map::R`](R) reader structure"]
impl crate::Readable for CpuIntrFromCpu2MapSpec {}
#[doc = "`write(|w| ..)` method takes [`cpu_intr_from_cpu_2_map::W`](W) writer structure"]
impl crate::Writable for CpuIntrFromCpu2MapSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CPU_INTR_FROM_CPU_2_MAP to value 0"]
impl crate::Resettable for CpuIntrFromCpu2MapSpec {}
