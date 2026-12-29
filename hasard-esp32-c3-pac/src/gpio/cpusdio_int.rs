#[doc = "Register `CPUSDIO_INT` reader"]
pub type R = crate::R<CpusdioIntSpec>;
#[doc = "Field `SDIO_INT` reader - GPIO CPUSDIO interrupt status register for GPIO0-25"]
pub type SdioIntR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:25 - GPIO CPUSDIO interrupt status register for GPIO0-25"]
    #[inline(always)]
    pub fn sdio_int(&self) -> SdioIntR {
        SdioIntR::new(self.bits & 0x03ff_ffff)
    }
}
#[doc = "GPIO CPUSDIO interrupt status register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpusdio_int::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CpusdioIntSpec;
impl crate::RegisterSpec for CpusdioIntSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cpusdio_int::R`](R) reader structure"]
impl crate::Readable for CpusdioIntSpec {}
#[doc = "`reset()` method sets CPUSDIO_INT to value 0"]
impl crate::Resettable for CpusdioIntSpec {}
