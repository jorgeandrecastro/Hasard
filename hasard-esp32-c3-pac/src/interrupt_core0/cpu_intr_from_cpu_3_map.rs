#[doc = "Register `CPU_INTR_FROM_CPU_3_MAP` reader"]
pub type R = crate::R<CpuIntrFromCpu3MapSpec>;
#[doc = "Register `CPU_INTR_FROM_CPU_3_MAP` writer"]
pub type W = crate::W<CpuIntrFromCpu3MapSpec>;
#[doc = "Field `CPU_INTR_FROM_CPU_3_MAP` reader - reg_core0_cpu_intr_from_cpu_3_map"]
pub type CpuIntrFromCpu3MapR = crate::FieldReader;
#[doc = "Field `CPU_INTR_FROM_CPU_3_MAP` writer - reg_core0_cpu_intr_from_cpu_3_map"]
pub type CpuIntrFromCpu3MapW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
impl R {
    #[doc = "Bits 0:4 - reg_core0_cpu_intr_from_cpu_3_map"]
    #[inline(always)]
    pub fn cpu_intr_from_cpu_3_map(&self) -> CpuIntrFromCpu3MapR {
        CpuIntrFromCpu3MapR::new((self.bits & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:4 - reg_core0_cpu_intr_from_cpu_3_map"]
    #[inline(always)]
    pub fn cpu_intr_from_cpu_3_map(&mut self) -> CpuIntrFromCpu3MapW<'_, CpuIntrFromCpu3MapSpec> {
        CpuIntrFromCpu3MapW::new(self, 0)
    }
}
#[doc = "cpu from cpu 3 intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_intr_from_cpu_3_map::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_intr_from_cpu_3_map::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CpuIntrFromCpu3MapSpec;
impl crate::RegisterSpec for CpuIntrFromCpu3MapSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cpu_intr_from_cpu_3_map::R`](R) reader structure"]
impl crate::Readable for CpuIntrFromCpu3MapSpec {}
#[doc = "`write(|w| ..)` method takes [`cpu_intr_from_cpu_3_map::W`](W) writer structure"]
impl crate::Writable for CpuIntrFromCpu3MapSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CPU_INTR_FROM_CPU_3_MAP to value 0"]
impl crate::Resettable for CpuIntrFromCpu3MapSpec {}
