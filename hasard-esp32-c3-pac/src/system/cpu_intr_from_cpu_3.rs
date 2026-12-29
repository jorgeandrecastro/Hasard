#[doc = "Register `CPU_INTR_FROM_CPU_3` reader"]
pub type R = crate::R<CpuIntrFromCpu3Spec>;
#[doc = "Register `CPU_INTR_FROM_CPU_3` writer"]
pub type W = crate::W<CpuIntrFromCpu3Spec>;
#[doc = "Field `CPU_INTR_FROM_CPU_3` reader - reg_cpu_intr_from_cpu_3"]
pub type CpuIntrFromCpu3R = crate::BitReader;
#[doc = "Field `CPU_INTR_FROM_CPU_3` writer - reg_cpu_intr_from_cpu_3"]
pub type CpuIntrFromCpu3W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - reg_cpu_intr_from_cpu_3"]
    #[inline(always)]
    pub fn cpu_intr_from_cpu_3(&self) -> CpuIntrFromCpu3R {
        CpuIntrFromCpu3R::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - reg_cpu_intr_from_cpu_3"]
    #[inline(always)]
    pub fn cpu_intr_from_cpu_3(&mut self) -> CpuIntrFromCpu3W<'_, CpuIntrFromCpu3Spec> {
        CpuIntrFromCpu3W::new(self, 0)
    }
}
#[doc = "interrupt generate register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_intr_from_cpu_3::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_intr_from_cpu_3::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CpuIntrFromCpu3Spec;
impl crate::RegisterSpec for CpuIntrFromCpu3Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cpu_intr_from_cpu_3::R`](R) reader structure"]
impl crate::Readable for CpuIntrFromCpu3Spec {}
#[doc = "`write(|w| ..)` method takes [`cpu_intr_from_cpu_3::W`](W) writer structure"]
impl crate::Writable for CpuIntrFromCpu3Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CPU_INTR_FROM_CPU_3 to value 0"]
impl crate::Resettable for CpuIntrFromCpu3Spec {}
