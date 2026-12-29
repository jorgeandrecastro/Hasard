#[doc = "Register `CPU_INT_PRI_4` reader"]
pub type R = crate::R<CpuIntPri4Spec>;
#[doc = "Register `CPU_INT_PRI_4` writer"]
pub type W = crate::W<CpuIntPri4Spec>;
#[doc = "Field `CPU_PRI_4_MAP` reader - reg_core0_cpu_pri_4_map"]
pub type CpuPri4MapR = crate::FieldReader;
#[doc = "Field `CPU_PRI_4_MAP` writer - reg_core0_cpu_pri_4_map"]
pub type CpuPri4MapW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
impl R {
    #[doc = "Bits 0:3 - reg_core0_cpu_pri_4_map"]
    #[inline(always)]
    pub fn cpu_pri_4_map(&self) -> CpuPri4MapR {
        CpuPri4MapR::new((self.bits & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:3 - reg_core0_cpu_pri_4_map"]
    #[inline(always)]
    pub fn cpu_pri_4_map(&mut self) -> CpuPri4MapW<'_, CpuIntPri4Spec> {
        CpuPri4MapW::new(self, 0)
    }
}
#[doc = "mac intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_int_pri_4::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_int_pri_4::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CpuIntPri4Spec;
impl crate::RegisterSpec for CpuIntPri4Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cpu_int_pri_4::R`](R) reader structure"]
impl crate::Readable for CpuIntPri4Spec {}
#[doc = "`write(|w| ..)` method takes [`cpu_int_pri_4::W`](W) writer structure"]
impl crate::Writable for CpuIntPri4Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CPU_INT_PRI_4 to value 0"]
impl crate::Resettable for CpuIntPri4Spec {}
