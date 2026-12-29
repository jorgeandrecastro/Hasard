#[doc = "Register `CPU_INTR_FROM_CPU_0` reader"]
pub type R = crate::R<CpuIntrFromCpu0Spec>;
#[doc = "Register `CPU_INTR_FROM_CPU_0` writer"]
pub type W = crate::W<CpuIntrFromCpu0Spec>;
#[doc = "Field `CPU_INTR_FROM_CPU_0` reader - reg_cpu_intr_from_cpu_0"]
pub type CpuIntrFromCpu0R = crate::BitReader;
#[doc = "Field `CPU_INTR_FROM_CPU_0` writer - reg_cpu_intr_from_cpu_0"]
pub type CpuIntrFromCpu0W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - reg_cpu_intr_from_cpu_0"]
    #[inline(always)]
    pub fn cpu_intr_from_cpu_0(&self) -> CpuIntrFromCpu0R {
        CpuIntrFromCpu0R::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - reg_cpu_intr_from_cpu_0"]
    #[inline(always)]
    pub fn cpu_intr_from_cpu_0(&mut self) -> CpuIntrFromCpu0W<'_, CpuIntrFromCpu0Spec> {
        CpuIntrFromCpu0W::new(self, 0)
    }
}
#[doc = "interrupt generate register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_intr_from_cpu_0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_intr_from_cpu_0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CpuIntrFromCpu0Spec;
impl crate::RegisterSpec for CpuIntrFromCpu0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cpu_intr_from_cpu_0::R`](R) reader structure"]
impl crate::Readable for CpuIntrFromCpu0Spec {}
#[doc = "`write(|w| ..)` method takes [`cpu_intr_from_cpu_0::W`](W) writer structure"]
impl crate::Writable for CpuIntrFromCpu0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CPU_INTR_FROM_CPU_0 to value 0"]
impl crate::Resettable for CpuIntrFromCpu0Spec {}
