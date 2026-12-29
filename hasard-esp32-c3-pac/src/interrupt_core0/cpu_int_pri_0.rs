#[doc = "Register `CPU_INT_PRI_0` reader"]
pub type R = crate::R<CpuIntPri0Spec>;
#[doc = "Register `CPU_INT_PRI_0` writer"]
pub type W = crate::W<CpuIntPri0Spec>;
#[doc = "Field `CPU_PRI_0_MAP` reader - reg_core0_cpu_pri_0_map"]
pub type CpuPri0MapR = crate::FieldReader;
#[doc = "Field `CPU_PRI_0_MAP` writer - reg_core0_cpu_pri_0_map"]
pub type CpuPri0MapW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
impl R {
    #[doc = "Bits 0:3 - reg_core0_cpu_pri_0_map"]
    #[inline(always)]
    pub fn cpu_pri_0_map(&self) -> CpuPri0MapR {
        CpuPri0MapR::new((self.bits & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:3 - reg_core0_cpu_pri_0_map"]
    #[inline(always)]
    pub fn cpu_pri_0_map(&mut self) -> CpuPri0MapW<'_, CpuIntPri0Spec> {
        CpuPri0MapW::new(self, 0)
    }
}
#[doc = "mac intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_int_pri_0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_int_pri_0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CpuIntPri0Spec;
impl crate::RegisterSpec for CpuIntPri0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cpu_int_pri_0::R`](R) reader structure"]
impl crate::Readable for CpuIntPri0Spec {}
#[doc = "`write(|w| ..)` method takes [`cpu_int_pri_0::W`](W) writer structure"]
impl crate::Writable for CpuIntPri0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CPU_INT_PRI_0 to value 0"]
impl crate::Resettable for CpuIntPri0Spec {}
