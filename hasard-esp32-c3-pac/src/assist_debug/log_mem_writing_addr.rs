#[doc = "Register `LOG_MEM_WRITING_ADDR` reader"]
pub type R = crate::R<LogMemWritingAddrSpec>;
#[doc = "Field `LOG_MEM_WRITING_ADDR` reader - reg_log_mem_writing_addr"]
pub type LogMemWritingAddrR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - reg_log_mem_writing_addr"]
    #[inline(always)]
    pub fn log_mem_writing_addr(&self) -> LogMemWritingAddrR {
        LogMemWritingAddrR::new(self.bits)
    }
}
#[doc = "ASSIST_DEBUG_LOG_MEM_WRITING_ADDR_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`log_mem_writing_addr::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct LogMemWritingAddrSpec;
impl crate::RegisterSpec for LogMemWritingAddrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`log_mem_writing_addr::R`](R) reader structure"]
impl crate::Readable for LogMemWritingAddrSpec {}
#[doc = "`reset()` method sets LOG_MEM_WRITING_ADDR to value 0"]
impl crate::Resettable for LogMemWritingAddrSpec {}
