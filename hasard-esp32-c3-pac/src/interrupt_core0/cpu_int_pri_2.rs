#[doc = "Register `CPU_INT_PRI_2` reader"]
pub type R = crate::R<CpuIntPri2Spec>;
#[doc = "Register `CPU_INT_PRI_2` writer"]
pub type W = crate::W<CpuIntPri2Spec>;
#[doc = "Field `CPU_PRI_2_MAP` reader - reg_core0_cpu_pri_2_map"]
pub type CpuPri2MapR = crate::FieldReader;
#[doc = "Field `CPU_PRI_2_MAP` writer - reg_core0_cpu_pri_2_map"]
pub type CpuPri2MapW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
impl R {
    #[doc = "Bits 0:3 - reg_core0_cpu_pri_2_map"]
    #[inline(always)]
    pub fn cpu_pri_2_map(&self) -> CpuPri2MapR {
        CpuPri2MapR::new((self.bits & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:3 - reg_core0_cpu_pri_2_map"]
    #[inline(always)]
    pub fn cpu_pri_2_map(&mut self) -> CpuPri2MapW<'_, CpuIntPri2Spec> {
        CpuPri2MapW::new(self, 0)
    }
}
#[doc = "mac intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_int_pri_2::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_int_pri_2::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CpuIntPri2Spec;
impl crate::RegisterSpec for CpuIntPri2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cpu_int_pri_2::R`](R) reader structure"]
impl crate::Readable for CpuIntPri2Spec {}
#[doc = "`write(|w| ..)` method takes [`cpu_int_pri_2::W`](W) writer structure"]
impl crate::Writable for CpuIntPri2Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CPU_INT_PRI_2 to value 0"]
impl crate::Resettable for CpuIntPri2Spec {}
