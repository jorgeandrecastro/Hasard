#[doc = "Register `CPU_INT_PRI_15` reader"]
pub type R = crate::R<CpuIntPri15Spec>;
#[doc = "Register `CPU_INT_PRI_15` writer"]
pub type W = crate::W<CpuIntPri15Spec>;
#[doc = "Field `CPU_PRI_15_MAP` reader - reg_core0_cpu_pri_15_map"]
pub type CpuPri15MapR = crate::FieldReader;
#[doc = "Field `CPU_PRI_15_MAP` writer - reg_core0_cpu_pri_15_map"]
pub type CpuPri15MapW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
impl R {
    #[doc = "Bits 0:3 - reg_core0_cpu_pri_15_map"]
    #[inline(always)]
    pub fn cpu_pri_15_map(&self) -> CpuPri15MapR {
        CpuPri15MapR::new((self.bits & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:3 - reg_core0_cpu_pri_15_map"]
    #[inline(always)]
    pub fn cpu_pri_15_map(&mut self) -> CpuPri15MapW<'_, CpuIntPri15Spec> {
        CpuPri15MapW::new(self, 0)
    }
}
#[doc = "mac intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_int_pri_15::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_int_pri_15::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CpuIntPri15Spec;
impl crate::RegisterSpec for CpuIntPri15Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cpu_int_pri_15::R`](R) reader structure"]
impl crate::Readable for CpuIntPri15Spec {}
#[doc = "`write(|w| ..)` method takes [`cpu_int_pri_15::W`](W) writer structure"]
impl crate::Writable for CpuIntPri15Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CPU_INT_PRI_15 to value 0"]
impl crate::Resettable for CpuIntPri15Spec {}
