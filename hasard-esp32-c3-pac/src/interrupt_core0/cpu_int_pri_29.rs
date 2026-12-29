#[doc = "Register `CPU_INT_PRI_29` reader"]
pub type R = crate::R<CpuIntPri29Spec>;
#[doc = "Register `CPU_INT_PRI_29` writer"]
pub type W = crate::W<CpuIntPri29Spec>;
#[doc = "Field `CPU_PRI_29_MAP` reader - reg_core0_cpu_pri_29_map"]
pub type CpuPri29MapR = crate::FieldReader;
#[doc = "Field `CPU_PRI_29_MAP` writer - reg_core0_cpu_pri_29_map"]
pub type CpuPri29MapW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
impl R {
    #[doc = "Bits 0:3 - reg_core0_cpu_pri_29_map"]
    #[inline(always)]
    pub fn cpu_pri_29_map(&self) -> CpuPri29MapR {
        CpuPri29MapR::new((self.bits & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:3 - reg_core0_cpu_pri_29_map"]
    #[inline(always)]
    pub fn cpu_pri_29_map(&mut self) -> CpuPri29MapW<'_, CpuIntPri29Spec> {
        CpuPri29MapW::new(self, 0)
    }
}
#[doc = "mac intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_int_pri_29::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_int_pri_29::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CpuIntPri29Spec;
impl crate::RegisterSpec for CpuIntPri29Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cpu_int_pri_29::R`](R) reader structure"]
impl crate::Readable for CpuIntPri29Spec {}
#[doc = "`write(|w| ..)` method takes [`cpu_int_pri_29::W`](W) writer structure"]
impl crate::Writable for CpuIntPri29Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CPU_INT_PRI_29 to value 0"]
impl crate::Resettable for CpuIntPri29Spec {}
