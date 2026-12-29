#[doc = "Register `CPU_INT_PRI_13` reader"]
pub type R = crate::R<CpuIntPri13Spec>;
#[doc = "Register `CPU_INT_PRI_13` writer"]
pub type W = crate::W<CpuIntPri13Spec>;
#[doc = "Field `CPU_PRI_13_MAP` reader - reg_core0_cpu_pri_13_map"]
pub type CpuPri13MapR = crate::FieldReader;
#[doc = "Field `CPU_PRI_13_MAP` writer - reg_core0_cpu_pri_13_map"]
pub type CpuPri13MapW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
impl R {
    #[doc = "Bits 0:3 - reg_core0_cpu_pri_13_map"]
    #[inline(always)]
    pub fn cpu_pri_13_map(&self) -> CpuPri13MapR {
        CpuPri13MapR::new((self.bits & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:3 - reg_core0_cpu_pri_13_map"]
    #[inline(always)]
    pub fn cpu_pri_13_map(&mut self) -> CpuPri13MapW<'_, CpuIntPri13Spec> {
        CpuPri13MapW::new(self, 0)
    }
}
#[doc = "mac intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_int_pri_13::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_int_pri_13::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CpuIntPri13Spec;
impl crate::RegisterSpec for CpuIntPri13Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cpu_int_pri_13::R`](R) reader structure"]
impl crate::Readable for CpuIntPri13Spec {}
#[doc = "`write(|w| ..)` method takes [`cpu_int_pri_13::W`](W) writer structure"]
impl crate::Writable for CpuIntPri13Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CPU_INT_PRI_13 to value 0"]
impl crate::Resettable for CpuIntPri13Spec {}
