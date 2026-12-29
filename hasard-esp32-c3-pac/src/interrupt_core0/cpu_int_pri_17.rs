#[doc = "Register `CPU_INT_PRI_17` reader"]
pub type R = crate::R<CpuIntPri17Spec>;
#[doc = "Register `CPU_INT_PRI_17` writer"]
pub type W = crate::W<CpuIntPri17Spec>;
#[doc = "Field `CPU_PRI_17_MAP` reader - reg_core0_cpu_pri_17_map"]
pub type CpuPri17MapR = crate::FieldReader;
#[doc = "Field `CPU_PRI_17_MAP` writer - reg_core0_cpu_pri_17_map"]
pub type CpuPri17MapW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
impl R {
    #[doc = "Bits 0:3 - reg_core0_cpu_pri_17_map"]
    #[inline(always)]
    pub fn cpu_pri_17_map(&self) -> CpuPri17MapR {
        CpuPri17MapR::new((self.bits & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:3 - reg_core0_cpu_pri_17_map"]
    #[inline(always)]
    pub fn cpu_pri_17_map(&mut self) -> CpuPri17MapW<'_, CpuIntPri17Spec> {
        CpuPri17MapW::new(self, 0)
    }
}
#[doc = "mac intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_int_pri_17::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_int_pri_17::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CpuIntPri17Spec;
impl crate::RegisterSpec for CpuIntPri17Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cpu_int_pri_17::R`](R) reader structure"]
impl crate::Readable for CpuIntPri17Spec {}
#[doc = "`write(|w| ..)` method takes [`cpu_int_pri_17::W`](W) writer structure"]
impl crate::Writable for CpuIntPri17Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CPU_INT_PRI_17 to value 0"]
impl crate::Resettable for CpuIntPri17Spec {}
