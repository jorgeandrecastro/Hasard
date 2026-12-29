#[doc = "Register `CPU_INT_PRI_11` reader"]
pub type R = crate::R<CpuIntPri11Spec>;
#[doc = "Register `CPU_INT_PRI_11` writer"]
pub type W = crate::W<CpuIntPri11Spec>;
#[doc = "Field `CPU_PRI_11_MAP` reader - reg_core0_cpu_pri_11_map"]
pub type CpuPri11MapR = crate::FieldReader;
#[doc = "Field `CPU_PRI_11_MAP` writer - reg_core0_cpu_pri_11_map"]
pub type CpuPri11MapW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
impl R {
    #[doc = "Bits 0:3 - reg_core0_cpu_pri_11_map"]
    #[inline(always)]
    pub fn cpu_pri_11_map(&self) -> CpuPri11MapR {
        CpuPri11MapR::new((self.bits & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:3 - reg_core0_cpu_pri_11_map"]
    #[inline(always)]
    pub fn cpu_pri_11_map(&mut self) -> CpuPri11MapW<'_, CpuIntPri11Spec> {
        CpuPri11MapW::new(self, 0)
    }
}
#[doc = "mac intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_int_pri_11::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_int_pri_11::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CpuIntPri11Spec;
impl crate::RegisterSpec for CpuIntPri11Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cpu_int_pri_11::R`](R) reader structure"]
impl crate::Readable for CpuIntPri11Spec {}
#[doc = "`write(|w| ..)` method takes [`cpu_int_pri_11::W`](W) writer structure"]
impl crate::Writable for CpuIntPri11Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CPU_INT_PRI_11 to value 0"]
impl crate::Resettable for CpuIntPri11Spec {}
