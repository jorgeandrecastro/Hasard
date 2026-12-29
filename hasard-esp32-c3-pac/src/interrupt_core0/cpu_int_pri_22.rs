#[doc = "Register `CPU_INT_PRI_22` reader"]
pub type R = crate::R<CpuIntPri22Spec>;
#[doc = "Register `CPU_INT_PRI_22` writer"]
pub type W = crate::W<CpuIntPri22Spec>;
#[doc = "Field `CPU_PRI_22_MAP` reader - reg_core0_cpu_pri_22_map"]
pub type CpuPri22MapR = crate::FieldReader;
#[doc = "Field `CPU_PRI_22_MAP` writer - reg_core0_cpu_pri_22_map"]
pub type CpuPri22MapW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
impl R {
    #[doc = "Bits 0:3 - reg_core0_cpu_pri_22_map"]
    #[inline(always)]
    pub fn cpu_pri_22_map(&self) -> CpuPri22MapR {
        CpuPri22MapR::new((self.bits & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:3 - reg_core0_cpu_pri_22_map"]
    #[inline(always)]
    pub fn cpu_pri_22_map(&mut self) -> CpuPri22MapW<'_, CpuIntPri22Spec> {
        CpuPri22MapW::new(self, 0)
    }
}
#[doc = "mac intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_int_pri_22::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_int_pri_22::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CpuIntPri22Spec;
impl crate::RegisterSpec for CpuIntPri22Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cpu_int_pri_22::R`](R) reader structure"]
impl crate::Readable for CpuIntPri22Spec {}
#[doc = "`write(|w| ..)` method takes [`cpu_int_pri_22::W`](W) writer structure"]
impl crate::Writable for CpuIntPri22Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CPU_INT_PRI_22 to value 0"]
impl crate::Resettable for CpuIntPri22Spec {}
