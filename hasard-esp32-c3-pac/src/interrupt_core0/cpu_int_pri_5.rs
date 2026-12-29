#[doc = "Register `CPU_INT_PRI_5` reader"]
pub type R = crate::R<CpuIntPri5Spec>;
#[doc = "Register `CPU_INT_PRI_5` writer"]
pub type W = crate::W<CpuIntPri5Spec>;
#[doc = "Field `CPU_PRI_5_MAP` reader - reg_core0_cpu_pri_5_map"]
pub type CpuPri5MapR = crate::FieldReader;
#[doc = "Field `CPU_PRI_5_MAP` writer - reg_core0_cpu_pri_5_map"]
pub type CpuPri5MapW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
impl R {
    #[doc = "Bits 0:3 - reg_core0_cpu_pri_5_map"]
    #[inline(always)]
    pub fn cpu_pri_5_map(&self) -> CpuPri5MapR {
        CpuPri5MapR::new((self.bits & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:3 - reg_core0_cpu_pri_5_map"]
    #[inline(always)]
    pub fn cpu_pri_5_map(&mut self) -> CpuPri5MapW<'_, CpuIntPri5Spec> {
        CpuPri5MapW::new(self, 0)
    }
}
#[doc = "mac intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_int_pri_5::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_int_pri_5::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CpuIntPri5Spec;
impl crate::RegisterSpec for CpuIntPri5Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cpu_int_pri_5::R`](R) reader structure"]
impl crate::Readable for CpuIntPri5Spec {}
#[doc = "`write(|w| ..)` method takes [`cpu_int_pri_5::W`](W) writer structure"]
impl crate::Writable for CpuIntPri5Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CPU_INT_PRI_5 to value 0"]
impl crate::Resettable for CpuIntPri5Spec {}
