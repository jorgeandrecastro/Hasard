#[doc = "Register `CPU_INT_PRI_20` reader"]
pub type R = crate::R<CpuIntPri20Spec>;
#[doc = "Register `CPU_INT_PRI_20` writer"]
pub type W = crate::W<CpuIntPri20Spec>;
#[doc = "Field `CPU_PRI_20_MAP` reader - reg_core0_cpu_pri_20_map"]
pub type CpuPri20MapR = crate::FieldReader;
#[doc = "Field `CPU_PRI_20_MAP` writer - reg_core0_cpu_pri_20_map"]
pub type CpuPri20MapW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
impl R {
    #[doc = "Bits 0:3 - reg_core0_cpu_pri_20_map"]
    #[inline(always)]
    pub fn cpu_pri_20_map(&self) -> CpuPri20MapR {
        CpuPri20MapR::new((self.bits & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:3 - reg_core0_cpu_pri_20_map"]
    #[inline(always)]
    pub fn cpu_pri_20_map(&mut self) -> CpuPri20MapW<'_, CpuIntPri20Spec> {
        CpuPri20MapW::new(self, 0)
    }
}
#[doc = "mac intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_int_pri_20::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_int_pri_20::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CpuIntPri20Spec;
impl crate::RegisterSpec for CpuIntPri20Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cpu_int_pri_20::R`](R) reader structure"]
impl crate::Readable for CpuIntPri20Spec {}
#[doc = "`write(|w| ..)` method takes [`cpu_int_pri_20::W`](W) writer structure"]
impl crate::Writable for CpuIntPri20Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CPU_INT_PRI_20 to value 0"]
impl crate::Resettable for CpuIntPri20Spec {}
