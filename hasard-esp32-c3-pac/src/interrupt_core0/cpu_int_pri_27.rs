#[doc = "Register `CPU_INT_PRI_27` reader"]
pub type R = crate::R<CpuIntPri27Spec>;
#[doc = "Register `CPU_INT_PRI_27` writer"]
pub type W = crate::W<CpuIntPri27Spec>;
#[doc = "Field `CPU_PRI_27_MAP` reader - reg_core0_cpu_pri_27_map"]
pub type CpuPri27MapR = crate::FieldReader;
#[doc = "Field `CPU_PRI_27_MAP` writer - reg_core0_cpu_pri_27_map"]
pub type CpuPri27MapW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
impl R {
    #[doc = "Bits 0:3 - reg_core0_cpu_pri_27_map"]
    #[inline(always)]
    pub fn cpu_pri_27_map(&self) -> CpuPri27MapR {
        CpuPri27MapR::new((self.bits & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:3 - reg_core0_cpu_pri_27_map"]
    #[inline(always)]
    pub fn cpu_pri_27_map(&mut self) -> CpuPri27MapW<'_, CpuIntPri27Spec> {
        CpuPri27MapW::new(self, 0)
    }
}
#[doc = "mac intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_int_pri_27::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_int_pri_27::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CpuIntPri27Spec;
impl crate::RegisterSpec for CpuIntPri27Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cpu_int_pri_27::R`](R) reader structure"]
impl crate::Readable for CpuIntPri27Spec {}
#[doc = "`write(|w| ..)` method takes [`cpu_int_pri_27::W`](W) writer structure"]
impl crate::Writable for CpuIntPri27Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CPU_INT_PRI_27 to value 0"]
impl crate::Resettable for CpuIntPri27Spec {}
