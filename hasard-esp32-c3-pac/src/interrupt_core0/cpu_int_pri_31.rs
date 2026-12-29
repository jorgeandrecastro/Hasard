#[doc = "Register `CPU_INT_PRI_31` reader"]
pub type R = crate::R<CpuIntPri31Spec>;
#[doc = "Register `CPU_INT_PRI_31` writer"]
pub type W = crate::W<CpuIntPri31Spec>;
#[doc = "Field `CPU_PRI_31_MAP` reader - reg_core0_cpu_pri_31_map"]
pub type CpuPri31MapR = crate::FieldReader;
#[doc = "Field `CPU_PRI_31_MAP` writer - reg_core0_cpu_pri_31_map"]
pub type CpuPri31MapW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
impl R {
    #[doc = "Bits 0:3 - reg_core0_cpu_pri_31_map"]
    #[inline(always)]
    pub fn cpu_pri_31_map(&self) -> CpuPri31MapR {
        CpuPri31MapR::new((self.bits & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:3 - reg_core0_cpu_pri_31_map"]
    #[inline(always)]
    pub fn cpu_pri_31_map(&mut self) -> CpuPri31MapW<'_, CpuIntPri31Spec> {
        CpuPri31MapW::new(self, 0)
    }
}
#[doc = "mac intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_int_pri_31::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_int_pri_31::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CpuIntPri31Spec;
impl crate::RegisterSpec for CpuIntPri31Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cpu_int_pri_31::R`](R) reader structure"]
impl crate::Readable for CpuIntPri31Spec {}
#[doc = "`write(|w| ..)` method takes [`cpu_int_pri_31::W`](W) writer structure"]
impl crate::Writable for CpuIntPri31Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CPU_INT_PRI_31 to value 0"]
impl crate::Resettable for CpuIntPri31Spec {}
