#[doc = "Register `PCPU_INT` reader"]
pub type R = crate::R<PcpuIntSpec>;
#[doc = "Field `PROCPU_INT` reader - GPIO PRO_CPU interrupt status register for GPIO0-25"]
pub type ProcpuIntR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:25 - GPIO PRO_CPU interrupt status register for GPIO0-25"]
    #[inline(always)]
    pub fn procpu_int(&self) -> ProcpuIntR {
        ProcpuIntR::new(self.bits & 0x03ff_ffff)
    }
}
#[doc = "GPIO PRO_CPU interrupt status register\n\nYou can [`read`](crate::Reg::read) this register and get [`pcpu_int::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PcpuIntSpec;
impl crate::RegisterSpec for PcpuIntSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pcpu_int::R`](R) reader structure"]
impl crate::Readable for PcpuIntSpec {}
#[doc = "`reset()` method sets PCPU_INT to value 0"]
impl crate::Resettable for PcpuIntSpec {}
