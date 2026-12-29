#[doc = "Register `CPU_INTR_FROM_CPU_2` reader"]
pub type R = crate::R<CpuIntrFromCpu2Spec>;
#[doc = "Register `CPU_INTR_FROM_CPU_2` writer"]
pub type W = crate::W<CpuIntrFromCpu2Spec>;
#[doc = "Field `CPU_INTR_FROM_CPU_2` reader - reg_cpu_intr_from_cpu_2"]
pub type CpuIntrFromCpu2R = crate::BitReader;
#[doc = "Field `CPU_INTR_FROM_CPU_2` writer - reg_cpu_intr_from_cpu_2"]
pub type CpuIntrFromCpu2W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - reg_cpu_intr_from_cpu_2"]
    #[inline(always)]
    pub fn cpu_intr_from_cpu_2(&self) -> CpuIntrFromCpu2R {
        CpuIntrFromCpu2R::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - reg_cpu_intr_from_cpu_2"]
    #[inline(always)]
    pub fn cpu_intr_from_cpu_2(&mut self) -> CpuIntrFromCpu2W<'_, CpuIntrFromCpu2Spec> {
        CpuIntrFromCpu2W::new(self, 0)
    }
}
#[doc = "interrupt generate register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_intr_from_cpu_2::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_intr_from_cpu_2::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CpuIntrFromCpu2Spec;
impl crate::RegisterSpec for CpuIntrFromCpu2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cpu_intr_from_cpu_2::R`](R) reader structure"]
impl crate::Readable for CpuIntrFromCpu2Spec {}
#[doc = "`write(|w| ..)` method takes [`cpu_intr_from_cpu_2::W`](W) writer structure"]
impl crate::Writable for CpuIntrFromCpu2Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CPU_INTR_FROM_CPU_2 to value 0"]
impl crate::Resettable for CpuIntrFromCpu2Spec {}
