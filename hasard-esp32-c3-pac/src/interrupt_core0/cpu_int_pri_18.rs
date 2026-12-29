#[doc = "Register `CPU_INT_PRI_18` reader"]
pub type R = crate::R<CpuIntPri18Spec>;
#[doc = "Register `CPU_INT_PRI_18` writer"]
pub type W = crate::W<CpuIntPri18Spec>;
#[doc = "Field `CPU_PRI_18_MAP` reader - reg_core0_cpu_pri_18_map"]
pub type CpuPri18MapR = crate::FieldReader;
#[doc = "Field `CPU_PRI_18_MAP` writer - reg_core0_cpu_pri_18_map"]
pub type CpuPri18MapW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
impl R {
    #[doc = "Bits 0:3 - reg_core0_cpu_pri_18_map"]
    #[inline(always)]
    pub fn cpu_pri_18_map(&self) -> CpuPri18MapR {
        CpuPri18MapR::new((self.bits & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:3 - reg_core0_cpu_pri_18_map"]
    #[inline(always)]
    pub fn cpu_pri_18_map(&mut self) -> CpuPri18MapW<'_, CpuIntPri18Spec> {
        CpuPri18MapW::new(self, 0)
    }
}
#[doc = "mac intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_int_pri_18::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_int_pri_18::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CpuIntPri18Spec;
impl crate::RegisterSpec for CpuIntPri18Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cpu_int_pri_18::R`](R) reader structure"]
impl crate::Readable for CpuIntPri18Spec {}
#[doc = "`write(|w| ..)` method takes [`cpu_int_pri_18::W`](W) writer structure"]
impl crate::Writable for CpuIntPri18Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CPU_INT_PRI_18 to value 0"]
impl crate::Resettable for CpuIntPri18Spec {}
