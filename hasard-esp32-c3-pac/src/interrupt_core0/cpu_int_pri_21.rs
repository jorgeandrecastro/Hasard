#[doc = "Register `CPU_INT_PRI_21` reader"]
pub type R = crate::R<CpuIntPri21Spec>;
#[doc = "Register `CPU_INT_PRI_21` writer"]
pub type W = crate::W<CpuIntPri21Spec>;
#[doc = "Field `CPU_PRI_21_MAP` reader - reg_core0_cpu_pri_21_map"]
pub type CpuPri21MapR = crate::FieldReader;
#[doc = "Field `CPU_PRI_21_MAP` writer - reg_core0_cpu_pri_21_map"]
pub type CpuPri21MapW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
impl R {
    #[doc = "Bits 0:3 - reg_core0_cpu_pri_21_map"]
    #[inline(always)]
    pub fn cpu_pri_21_map(&self) -> CpuPri21MapR {
        CpuPri21MapR::new((self.bits & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:3 - reg_core0_cpu_pri_21_map"]
    #[inline(always)]
    pub fn cpu_pri_21_map(&mut self) -> CpuPri21MapW<'_, CpuIntPri21Spec> {
        CpuPri21MapW::new(self, 0)
    }
}
#[doc = "mac intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_int_pri_21::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_int_pri_21::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CpuIntPri21Spec;
impl crate::RegisterSpec for CpuIntPri21Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cpu_int_pri_21::R`](R) reader structure"]
impl crate::Readable for CpuIntPri21Spec {}
#[doc = "`write(|w| ..)` method takes [`cpu_int_pri_21::W`](W) writer structure"]
impl crate::Writable for CpuIntPri21Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CPU_INT_PRI_21 to value 0"]
impl crate::Resettable for CpuIntPri21Spec {}
