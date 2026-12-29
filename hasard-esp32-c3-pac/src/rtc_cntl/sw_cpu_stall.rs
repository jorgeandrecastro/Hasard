#[doc = "Register `SW_CPU_STALL` reader"]
pub type R = crate::R<SwCpuStallSpec>;
#[doc = "Register `SW_CPU_STALL` writer"]
pub type W = crate::W<SwCpuStallSpec>;
#[doc = "Field `SW_STALL_APPCPU_C1` reader - {reg_sw_stall_appcpu_c1\\[5:0\\]"]
pub type SwStallAppcpuC1R = crate::FieldReader;
#[doc = "Field `SW_STALL_APPCPU_C1` writer - {reg_sw_stall_appcpu_c1\\[5:0\\]"]
pub type SwStallAppcpuC1W<'a, REG> = crate::FieldWriter<'a, REG, 6>;
#[doc = "Field `SW_STALL_PROCPU_C1` reader - stall cpu by software"]
pub type SwStallProcpuC1R = crate::FieldReader;
#[doc = "Field `SW_STALL_PROCPU_C1` writer - stall cpu by software"]
pub type SwStallProcpuC1W<'a, REG> = crate::FieldWriter<'a, REG, 6>;
impl R {
    #[doc = "Bits 20:25 - {reg_sw_stall_appcpu_c1\\[5:0\\]"]
    #[inline(always)]
    pub fn sw_stall_appcpu_c1(&self) -> SwStallAppcpuC1R {
        SwStallAppcpuC1R::new(((self.bits >> 20) & 0x3f) as u8)
    }
    #[doc = "Bits 26:31 - stall cpu by software"]
    #[inline(always)]
    pub fn sw_stall_procpu_c1(&self) -> SwStallProcpuC1R {
        SwStallProcpuC1R::new(((self.bits >> 26) & 0x3f) as u8)
    }
}
impl W {
    #[doc = "Bits 20:25 - {reg_sw_stall_appcpu_c1\\[5:0\\]"]
    #[inline(always)]
    pub fn sw_stall_appcpu_c1(&mut self) -> SwStallAppcpuC1W<'_, SwCpuStallSpec> {
        SwStallAppcpuC1W::new(self, 20)
    }
    #[doc = "Bits 26:31 - stall cpu by software"]
    #[inline(always)]
    pub fn sw_stall_procpu_c1(&mut self) -> SwStallProcpuC1W<'_, SwCpuStallSpec> {
        SwStallProcpuC1W::new(self, 26)
    }
}
#[doc = "rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`sw_cpu_stall::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`sw_cpu_stall::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SwCpuStallSpec;
impl crate::RegisterSpec for SwCpuStallSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`sw_cpu_stall::R`](R) reader structure"]
impl crate::Readable for SwCpuStallSpec {}
#[doc = "`write(|w| ..)` method takes [`sw_cpu_stall::W`](W) writer structure"]
impl crate::Writable for SwCpuStallSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets SW_CPU_STALL to value 0"]
impl crate::Resettable for SwCpuStallSpec {}
