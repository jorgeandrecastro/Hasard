#[doc = "Register `CPU_INT_PRI_25` reader"]
pub type R = crate::R<CpuIntPri25Spec>;
#[doc = "Register `CPU_INT_PRI_25` writer"]
pub type W = crate::W<CpuIntPri25Spec>;
#[doc = "Field `CPU_PRI_25_MAP` reader - reg_core0_cpu_pri_25_map"]
pub type CpuPri25MapR = crate::FieldReader;
#[doc = "Field `CPU_PRI_25_MAP` writer - reg_core0_cpu_pri_25_map"]
pub type CpuPri25MapW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
impl R {
    #[doc = "Bits 0:3 - reg_core0_cpu_pri_25_map"]
    #[inline(always)]
    pub fn cpu_pri_25_map(&self) -> CpuPri25MapR {
        CpuPri25MapR::new((self.bits & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:3 - reg_core0_cpu_pri_25_map"]
    #[inline(always)]
    pub fn cpu_pri_25_map(&mut self) -> CpuPri25MapW<'_, CpuIntPri25Spec> {
        CpuPri25MapW::new(self, 0)
    }
}
#[doc = "mac intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_int_pri_25::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_int_pri_25::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CpuIntPri25Spec;
impl crate::RegisterSpec for CpuIntPri25Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cpu_int_pri_25::R`](R) reader structure"]
impl crate::Readable for CpuIntPri25Spec {}
#[doc = "`write(|w| ..)` method takes [`cpu_int_pri_25::W`](W) writer structure"]
impl crate::Writable for CpuIntPri25Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CPU_INT_PRI_25 to value 0"]
impl crate::Resettable for CpuIntPri25Spec {}
