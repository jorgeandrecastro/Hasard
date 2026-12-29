#[doc = "Register `CPU_INT_PRI_7` reader"]
pub type R = crate::R<CpuIntPri7Spec>;
#[doc = "Register `CPU_INT_PRI_7` writer"]
pub type W = crate::W<CpuIntPri7Spec>;
#[doc = "Field `CPU_PRI_7_MAP` reader - reg_core0_cpu_pri_7_map"]
pub type CpuPri7MapR = crate::FieldReader;
#[doc = "Field `CPU_PRI_7_MAP` writer - reg_core0_cpu_pri_7_map"]
pub type CpuPri7MapW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
impl R {
    #[doc = "Bits 0:3 - reg_core0_cpu_pri_7_map"]
    #[inline(always)]
    pub fn cpu_pri_7_map(&self) -> CpuPri7MapR {
        CpuPri7MapR::new((self.bits & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:3 - reg_core0_cpu_pri_7_map"]
    #[inline(always)]
    pub fn cpu_pri_7_map(&mut self) -> CpuPri7MapW<'_, CpuIntPri7Spec> {
        CpuPri7MapW::new(self, 0)
    }
}
#[doc = "mac intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_int_pri_7::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_int_pri_7::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CpuIntPri7Spec;
impl crate::RegisterSpec for CpuIntPri7Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cpu_int_pri_7::R`](R) reader structure"]
impl crate::Readable for CpuIntPri7Spec {}
#[doc = "`write(|w| ..)` method takes [`cpu_int_pri_7::W`](W) writer structure"]
impl crate::Writable for CpuIntPri7Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CPU_INT_PRI_7 to value 0"]
impl crate::Resettable for CpuIntPri7Spec {}
