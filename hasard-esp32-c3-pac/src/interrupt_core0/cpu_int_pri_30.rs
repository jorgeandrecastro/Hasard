#[doc = "Register `CPU_INT_PRI_30` reader"]
pub type R = crate::R<CpuIntPri30Spec>;
#[doc = "Register `CPU_INT_PRI_30` writer"]
pub type W = crate::W<CpuIntPri30Spec>;
#[doc = "Field `CPU_PRI_30_MAP` reader - reg_core0_cpu_pri_30_map"]
pub type CpuPri30MapR = crate::FieldReader;
#[doc = "Field `CPU_PRI_30_MAP` writer - reg_core0_cpu_pri_30_map"]
pub type CpuPri30MapW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
impl R {
    #[doc = "Bits 0:3 - reg_core0_cpu_pri_30_map"]
    #[inline(always)]
    pub fn cpu_pri_30_map(&self) -> CpuPri30MapR {
        CpuPri30MapR::new((self.bits & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:3 - reg_core0_cpu_pri_30_map"]
    #[inline(always)]
    pub fn cpu_pri_30_map(&mut self) -> CpuPri30MapW<'_, CpuIntPri30Spec> {
        CpuPri30MapW::new(self, 0)
    }
}
#[doc = "mac intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_int_pri_30::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_int_pri_30::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CpuIntPri30Spec;
impl crate::RegisterSpec for CpuIntPri30Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cpu_int_pri_30::R`](R) reader structure"]
impl crate::Readable for CpuIntPri30Spec {}
#[doc = "`write(|w| ..)` method takes [`cpu_int_pri_30::W`](W) writer structure"]
impl crate::Writable for CpuIntPri30Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CPU_INT_PRI_30 to value 0"]
impl crate::Resettable for CpuIntPri30Spec {}
