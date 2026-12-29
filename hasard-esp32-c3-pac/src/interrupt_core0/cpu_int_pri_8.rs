#[doc = "Register `CPU_INT_PRI_8` reader"]
pub type R = crate::R<CpuIntPri8Spec>;
#[doc = "Register `CPU_INT_PRI_8` writer"]
pub type W = crate::W<CpuIntPri8Spec>;
#[doc = "Field `CPU_PRI_8_MAP` reader - reg_core0_cpu_pri_8_map"]
pub type CpuPri8MapR = crate::FieldReader;
#[doc = "Field `CPU_PRI_8_MAP` writer - reg_core0_cpu_pri_8_map"]
pub type CpuPri8MapW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
impl R {
    #[doc = "Bits 0:3 - reg_core0_cpu_pri_8_map"]
    #[inline(always)]
    pub fn cpu_pri_8_map(&self) -> CpuPri8MapR {
        CpuPri8MapR::new((self.bits & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:3 - reg_core0_cpu_pri_8_map"]
    #[inline(always)]
    pub fn cpu_pri_8_map(&mut self) -> CpuPri8MapW<'_, CpuIntPri8Spec> {
        CpuPri8MapW::new(self, 0)
    }
}
#[doc = "mac intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_int_pri_8::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_int_pri_8::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CpuIntPri8Spec;
impl crate::RegisterSpec for CpuIntPri8Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cpu_int_pri_8::R`](R) reader structure"]
impl crate::Readable for CpuIntPri8Spec {}
#[doc = "`write(|w| ..)` method takes [`cpu_int_pri_8::W`](W) writer structure"]
impl crate::Writable for CpuIntPri8Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CPU_INT_PRI_8 to value 0"]
impl crate::Resettable for CpuIntPri8Spec {}
