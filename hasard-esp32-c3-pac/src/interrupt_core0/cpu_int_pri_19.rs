#[doc = "Register `CPU_INT_PRI_19` reader"]
pub type R = crate::R<CpuIntPri19Spec>;
#[doc = "Register `CPU_INT_PRI_19` writer"]
pub type W = crate::W<CpuIntPri19Spec>;
#[doc = "Field `CPU_PRI_19_MAP` reader - reg_core0_cpu_pri_19_map"]
pub type CpuPri19MapR = crate::FieldReader;
#[doc = "Field `CPU_PRI_19_MAP` writer - reg_core0_cpu_pri_19_map"]
pub type CpuPri19MapW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
impl R {
    #[doc = "Bits 0:3 - reg_core0_cpu_pri_19_map"]
    #[inline(always)]
    pub fn cpu_pri_19_map(&self) -> CpuPri19MapR {
        CpuPri19MapR::new((self.bits & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:3 - reg_core0_cpu_pri_19_map"]
    #[inline(always)]
    pub fn cpu_pri_19_map(&mut self) -> CpuPri19MapW<'_, CpuIntPri19Spec> {
        CpuPri19MapW::new(self, 0)
    }
}
#[doc = "mac intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_int_pri_19::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_int_pri_19::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CpuIntPri19Spec;
impl crate::RegisterSpec for CpuIntPri19Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cpu_int_pri_19::R`](R) reader structure"]
impl crate::Readable for CpuIntPri19Spec {}
#[doc = "`write(|w| ..)` method takes [`cpu_int_pri_19::W`](W) writer structure"]
impl crate::Writable for CpuIntPri19Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CPU_INT_PRI_19 to value 0"]
impl crate::Resettable for CpuIntPri19Spec {}
