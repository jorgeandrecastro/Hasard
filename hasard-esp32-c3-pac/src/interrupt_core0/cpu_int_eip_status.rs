#[doc = "Register `CPU_INT_EIP_STATUS` reader"]
pub type R = crate::R<CpuIntEipStatusSpec>;
#[doc = "Field `CPU_INT_EIP_STATUS` reader - reg_core0_cpu_int_eip_status"]
pub type CpuIntEipStatusR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - reg_core0_cpu_int_eip_status"]
    #[inline(always)]
    pub fn cpu_int_eip_status(&self) -> CpuIntEipStatusR {
        CpuIntEipStatusR::new(self.bits)
    }
}
#[doc = "mac intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpu_int_eip_status::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CpuIntEipStatusSpec;
impl crate::RegisterSpec for CpuIntEipStatusSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cpu_int_eip_status::R`](R) reader structure"]
impl crate::Readable for CpuIntEipStatusSpec {}
#[doc = "`reset()` method sets CPU_INT_EIP_STATUS to value 0"]
impl crate::Resettable for CpuIntEipStatusSpec {}
