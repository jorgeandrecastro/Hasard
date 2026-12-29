#[doc = "Register `CPU_INTR_FROM_CPU_1` reader"]
pub type R = crate::R<CpuIntrFromCpu1Spec>;
#[doc = "Register `CPU_INTR_FROM_CPU_1` writer"]
pub type W = crate::W<CpuIntrFromCpu1Spec>;
#[doc = "Field `CPU_INTR_FROM_CPU_1` reader - reg_cpu_intr_from_cpu_1"]
pub type CpuIntrFromCpu1R = crate::BitReader;
#[doc = "Field `CPU_INTR_FROM_CPU_1` writer - reg_cpu_intr_from_cpu_1"]
pub type CpuIntrFromCpu1W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - reg_cpu_intr_from_cpu_1"]
    #[inline(always)]
    pub fn cpu_intr_from_cpu_1(&self) -> CpuIntrFromCpu1R {
        CpuIntrFromCpu1R::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - reg_cpu_intr_from_cpu_1"]
    #[inline(always)]
    pub fn cpu_intr_from_cpu_1(&mut self) -> CpuIntrFromCpu1W<'_, CpuIntrFromCpu1Spec> {
        CpuIntrFromCpu1W::new(self, 0)
    }
}
#[doc = "interrupt generate register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_intr_from_cpu_1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_intr_from_cpu_1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CpuIntrFromCpu1Spec;
impl crate::RegisterSpec for CpuIntrFromCpu1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cpu_intr_from_cpu_1::R`](R) reader structure"]
impl crate::Readable for CpuIntrFromCpu1Spec {}
#[doc = "`write(|w| ..)` method takes [`cpu_intr_from_cpu_1::W`](W) writer structure"]
impl crate::Writable for CpuIntrFromCpu1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CPU_INTR_FROM_CPU_1 to value 0"]
impl crate::Resettable for CpuIntrFromCpu1Spec {}
