#[doc = "Register `CPU_INT_PRI_6` reader"]
pub type R = crate::R<CpuIntPri6Spec>;
#[doc = "Register `CPU_INT_PRI_6` writer"]
pub type W = crate::W<CpuIntPri6Spec>;
#[doc = "Field `CPU_PRI_6_MAP` reader - reg_core0_cpu_pri_6_map"]
pub type CpuPri6MapR = crate::FieldReader;
#[doc = "Field `CPU_PRI_6_MAP` writer - reg_core0_cpu_pri_6_map"]
pub type CpuPri6MapW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
impl R {
    #[doc = "Bits 0:3 - reg_core0_cpu_pri_6_map"]
    #[inline(always)]
    pub fn cpu_pri_6_map(&self) -> CpuPri6MapR {
        CpuPri6MapR::new((self.bits & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:3 - reg_core0_cpu_pri_6_map"]
    #[inline(always)]
    pub fn cpu_pri_6_map(&mut self) -> CpuPri6MapW<'_, CpuIntPri6Spec> {
        CpuPri6MapW::new(self, 0)
    }
}
#[doc = "mac intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_int_pri_6::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_int_pri_6::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CpuIntPri6Spec;
impl crate::RegisterSpec for CpuIntPri6Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cpu_int_pri_6::R`](R) reader structure"]
impl crate::Readable for CpuIntPri6Spec {}
#[doc = "`write(|w| ..)` method takes [`cpu_int_pri_6::W`](W) writer structure"]
impl crate::Writable for CpuIntPri6Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CPU_INT_PRI_6 to value 0"]
impl crate::Resettable for CpuIntPri6Spec {}
