#[doc = "Register `CPU_INT_PRI_10` reader"]
pub type R = crate::R<CpuIntPri10Spec>;
#[doc = "Register `CPU_INT_PRI_10` writer"]
pub type W = crate::W<CpuIntPri10Spec>;
#[doc = "Field `CPU_PRI_10_MAP` reader - reg_core0_cpu_pri_10_map"]
pub type CpuPri10MapR = crate::FieldReader;
#[doc = "Field `CPU_PRI_10_MAP` writer - reg_core0_cpu_pri_10_map"]
pub type CpuPri10MapW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
impl R {
    #[doc = "Bits 0:3 - reg_core0_cpu_pri_10_map"]
    #[inline(always)]
    pub fn cpu_pri_10_map(&self) -> CpuPri10MapR {
        CpuPri10MapR::new((self.bits & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:3 - reg_core0_cpu_pri_10_map"]
    #[inline(always)]
    pub fn cpu_pri_10_map(&mut self) -> CpuPri10MapW<'_, CpuIntPri10Spec> {
        CpuPri10MapW::new(self, 0)
    }
}
#[doc = "mac intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_int_pri_10::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_int_pri_10::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CpuIntPri10Spec;
impl crate::RegisterSpec for CpuIntPri10Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cpu_int_pri_10::R`](R) reader structure"]
impl crate::Readable for CpuIntPri10Spec {}
#[doc = "`write(|w| ..)` method takes [`cpu_int_pri_10::W`](W) writer structure"]
impl crate::Writable for CpuIntPri10Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CPU_INT_PRI_10 to value 0"]
impl crate::Resettable for CpuIntPri10Spec {}
