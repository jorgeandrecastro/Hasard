#[doc = "Register `CPU_INT_PRI_14` reader"]
pub type R = crate::R<CpuIntPri14Spec>;
#[doc = "Register `CPU_INT_PRI_14` writer"]
pub type W = crate::W<CpuIntPri14Spec>;
#[doc = "Field `CPU_PRI_14_MAP` reader - reg_core0_cpu_pri_14_map"]
pub type CpuPri14MapR = crate::FieldReader;
#[doc = "Field `CPU_PRI_14_MAP` writer - reg_core0_cpu_pri_14_map"]
pub type CpuPri14MapW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
impl R {
    #[doc = "Bits 0:3 - reg_core0_cpu_pri_14_map"]
    #[inline(always)]
    pub fn cpu_pri_14_map(&self) -> CpuPri14MapR {
        CpuPri14MapR::new((self.bits & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:3 - reg_core0_cpu_pri_14_map"]
    #[inline(always)]
    pub fn cpu_pri_14_map(&mut self) -> CpuPri14MapW<'_, CpuIntPri14Spec> {
        CpuPri14MapW::new(self, 0)
    }
}
#[doc = "mac intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_int_pri_14::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_int_pri_14::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CpuIntPri14Spec;
impl crate::RegisterSpec for CpuIntPri14Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cpu_int_pri_14::R`](R) reader structure"]
impl crate::Readable for CpuIntPri14Spec {}
#[doc = "`write(|w| ..)` method takes [`cpu_int_pri_14::W`](W) writer structure"]
impl crate::Writable for CpuIntPri14Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CPU_INT_PRI_14 to value 0"]
impl crate::Resettable for CpuIntPri14Spec {}
