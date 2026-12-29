#[doc = "Register `CPU_INT_PRI_9` reader"]
pub type R = crate::R<CpuIntPri9Spec>;
#[doc = "Register `CPU_INT_PRI_9` writer"]
pub type W = crate::W<CpuIntPri9Spec>;
#[doc = "Field `CPU_PRI_9_MAP` reader - reg_core0_cpu_pri_9_map"]
pub type CpuPri9MapR = crate::FieldReader;
#[doc = "Field `CPU_PRI_9_MAP` writer - reg_core0_cpu_pri_9_map"]
pub type CpuPri9MapW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
impl R {
    #[doc = "Bits 0:3 - reg_core0_cpu_pri_9_map"]
    #[inline(always)]
    pub fn cpu_pri_9_map(&self) -> CpuPri9MapR {
        CpuPri9MapR::new((self.bits & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:3 - reg_core0_cpu_pri_9_map"]
    #[inline(always)]
    pub fn cpu_pri_9_map(&mut self) -> CpuPri9MapW<'_, CpuIntPri9Spec> {
        CpuPri9MapW::new(self, 0)
    }
}
#[doc = "mac intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_int_pri_9::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_int_pri_9::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CpuIntPri9Spec;
impl crate::RegisterSpec for CpuIntPri9Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cpu_int_pri_9::R`](R) reader structure"]
impl crate::Readable for CpuIntPri9Spec {}
#[doc = "`write(|w| ..)` method takes [`cpu_int_pri_9::W`](W) writer structure"]
impl crate::Writable for CpuIntPri9Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CPU_INT_PRI_9 to value 0"]
impl crate::Resettable for CpuIntPri9Spec {}
