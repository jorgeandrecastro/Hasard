#[doc = "Register `CPU_INT_PRI_23` reader"]
pub type R = crate::R<CpuIntPri23Spec>;
#[doc = "Register `CPU_INT_PRI_23` writer"]
pub type W = crate::W<CpuIntPri23Spec>;
#[doc = "Field `CPU_PRI_23_MAP` reader - reg_core0_cpu_pri_23_map"]
pub type CpuPri23MapR = crate::FieldReader;
#[doc = "Field `CPU_PRI_23_MAP` writer - reg_core0_cpu_pri_23_map"]
pub type CpuPri23MapW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
impl R {
    #[doc = "Bits 0:3 - reg_core0_cpu_pri_23_map"]
    #[inline(always)]
    pub fn cpu_pri_23_map(&self) -> CpuPri23MapR {
        CpuPri23MapR::new((self.bits & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:3 - reg_core0_cpu_pri_23_map"]
    #[inline(always)]
    pub fn cpu_pri_23_map(&mut self) -> CpuPri23MapW<'_, CpuIntPri23Spec> {
        CpuPri23MapW::new(self, 0)
    }
}
#[doc = "mac intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_int_pri_23::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_int_pri_23::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CpuIntPri23Spec;
impl crate::RegisterSpec for CpuIntPri23Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cpu_int_pri_23::R`](R) reader structure"]
impl crate::Readable for CpuIntPri23Spec {}
#[doc = "`write(|w| ..)` method takes [`cpu_int_pri_23::W`](W) writer structure"]
impl crate::Writable for CpuIntPri23Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CPU_INT_PRI_23 to value 0"]
impl crate::Resettable for CpuIntPri23Spec {}
