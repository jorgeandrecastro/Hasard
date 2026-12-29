#[doc = "Register `CPU_INT_CLEAR` reader"]
pub type R = crate::R<CpuIntClearSpec>;
#[doc = "Register `CPU_INT_CLEAR` writer"]
pub type W = crate::W<CpuIntClearSpec>;
#[doc = "Field `CPU_INT_CLEAR` reader - reg_core0_cpu_int_clear"]
pub type CpuIntClearR = crate::FieldReader<u32>;
#[doc = "Field `CPU_INT_CLEAR` writer - reg_core0_cpu_int_clear"]
pub type CpuIntClearW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - reg_core0_cpu_int_clear"]
    #[inline(always)]
    pub fn cpu_int_clear(&self) -> CpuIntClearR {
        CpuIntClearR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - reg_core0_cpu_int_clear"]
    #[inline(always)]
    pub fn cpu_int_clear(&mut self) -> CpuIntClearW<'_, CpuIntClearSpec> {
        CpuIntClearW::new(self, 0)
    }
}
#[doc = "mac intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_int_clear::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpu_int_clear::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CpuIntClearSpec;
impl crate::RegisterSpec for CpuIntClearSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cpu_int_clear::R`](R) reader structure"]
impl crate::Readable for CpuIntClearSpec {}
#[doc = "`write(|w| ..)` method takes [`cpu_int_clear::W`](W) writer structure"]
impl crate::Writable for CpuIntClearSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CPU_INT_CLEAR to value 0"]
impl crate::Resettable for CpuIntClearSpec {}
