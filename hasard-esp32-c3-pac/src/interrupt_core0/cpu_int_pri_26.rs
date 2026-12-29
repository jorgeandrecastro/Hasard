#[doc = "Register `CPU_INT_PRI_26` reader"]
pub type R = crate::R<CpuIntPri26Spec>;
#[doc = "Register `CPU_INT_PRI_26` writer"]
pub type W = crate::W<CpuIntPri26Spec>;
#[doc = "Field `CPU_PRI_26_MAP` reader - reg_core0_cpu_pri_26_map"]
pub type CpuPri26MapR = crate::FieldReader;
#[doc = "Field `CPU_PRI_26_MAP` writer - reg_core0_cpu_pri_26_map"]
pub type CpuPri26MapW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
impl R {
    #[doc = "Bits 0:3 - reg_core0_cpu_pri_26_map"]
    #[inline(always)]
    pub fn cpu_pri_26_map(&self) -> CpuPri26MapR {
        CpuPri26MapR::new((self.bits & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:3 - reg_core0_cpu_pri_26_map"]
    #[inline(always)]
    pub fn cpu_pri_26_map(&mut self) -> CpuPri26MapW<'_, CpuIntPri26Spec> {
        CpuPri26MapW::new(self, 0)
    }
}
#[doc = "mac intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_int_pri_26::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_int_pri_26::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CpuIntPri26Spec;
impl crate::RegisterSpec for CpuIntPri26Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cpu_int_pri_26::R`](R) reader structure"]
impl crate::Readable for CpuIntPri26Spec {}
#[doc = "`write(|w| ..)` method takes [`cpu_int_pri_26::W`](W) writer structure"]
impl crate::Writable for CpuIntPri26Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CPU_INT_PRI_26 to value 0"]
impl crate::Resettable for CpuIntPri26Spec {}
