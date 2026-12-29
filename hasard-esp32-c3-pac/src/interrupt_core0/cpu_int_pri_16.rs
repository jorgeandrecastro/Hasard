#[doc = "Register `CPU_INT_PRI_16` reader"]
pub type R = crate::R<CpuIntPri16Spec>;
#[doc = "Register `CPU_INT_PRI_16` writer"]
pub type W = crate::W<CpuIntPri16Spec>;
#[doc = "Field `CPU_PRI_16_MAP` reader - reg_core0_cpu_pri_16_map"]
pub type CpuPri16MapR = crate::FieldReader;
#[doc = "Field `CPU_PRI_16_MAP` writer - reg_core0_cpu_pri_16_map"]
pub type CpuPri16MapW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
impl R {
    #[doc = "Bits 0:3 - reg_core0_cpu_pri_16_map"]
    #[inline(always)]
    pub fn cpu_pri_16_map(&self) -> CpuPri16MapR {
        CpuPri16MapR::new((self.bits & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:3 - reg_core0_cpu_pri_16_map"]
    #[inline(always)]
    pub fn cpu_pri_16_map(&mut self) -> CpuPri16MapW<'_, CpuIntPri16Spec> {
        CpuPri16MapW::new(self, 0)
    }
}
#[doc = "mac intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_int_pri_16::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_int_pri_16::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CpuIntPri16Spec;
impl crate::RegisterSpec for CpuIntPri16Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cpu_int_pri_16::R`](R) reader structure"]
impl crate::Readable for CpuIntPri16Spec {}
#[doc = "`write(|w| ..)` method takes [`cpu_int_pri_16::W`](W) writer structure"]
impl crate::Writable for CpuIntPri16Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CPU_INT_PRI_16 to value 0"]
impl crate::Resettable for CpuIntPri16Spec {}
