#[doc = "Register `PCPU_NMI_INT` reader"]
pub type R = crate::R<PcpuNmiIntSpec>;
#[doc = "Field `PROCPU_NMI_INT` reader - GPIO PRO_CPU(not shielded) interrupt status register for GPIO0-25"]
pub type ProcpuNmiIntR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:25 - GPIO PRO_CPU(not shielded) interrupt status register for GPIO0-25"]
    #[inline(always)]
    pub fn procpu_nmi_int(&self) -> ProcpuNmiIntR {
        ProcpuNmiIntR::new(self.bits & 0x03ff_ffff)
    }
}
#[doc = "GPIO PRO_CPU(not shielded) interrupt status register\n\nYou can [`read`](crate::Reg::read) this register and get [`pcpu_nmi_int::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PcpuNmiIntSpec;
impl crate::RegisterSpec for PcpuNmiIntSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pcpu_nmi_int::R`](R) reader structure"]
impl crate::Readable for PcpuNmiIntSpec {}
#[doc = "`reset()` method sets PCPU_NMI_INT to value 0"]
impl crate::Resettable for PcpuNmiIntSpec {}
