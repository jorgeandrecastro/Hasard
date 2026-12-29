#[doc = "Register `LOG_MEM_FULL_FLAG` reader"]
pub type R = crate::R<LogMemFullFlagSpec>;
#[doc = "Register `LOG_MEM_FULL_FLAG` writer"]
pub type W = crate::W<LogMemFullFlagSpec>;
#[doc = "Field `LOG_MEM_FULL_FLAG` reader - reg_log_mem_full_flag"]
pub type LogMemFullFlagR = crate::BitReader;
#[doc = "Field `CLR_LOG_MEM_FULL_FLAG` reader - reg_clr_log_mem_full_flag"]
pub type ClrLogMemFullFlagR = crate::BitReader;
#[doc = "Field `CLR_LOG_MEM_FULL_FLAG` writer - reg_clr_log_mem_full_flag"]
pub type ClrLogMemFullFlagW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - reg_log_mem_full_flag"]
    #[inline(always)]
    pub fn log_mem_full_flag(&self) -> LogMemFullFlagR {
        LogMemFullFlagR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - reg_clr_log_mem_full_flag"]
    #[inline(always)]
    pub fn clr_log_mem_full_flag(&self) -> ClrLogMemFullFlagR {
        ClrLogMemFullFlagR::new(((self.bits >> 1) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 1 - reg_clr_log_mem_full_flag"]
    #[inline(always)]
    pub fn clr_log_mem_full_flag(&mut self) -> ClrLogMemFullFlagW<'_, LogMemFullFlagSpec> {
        ClrLogMemFullFlagW::new(self, 1)
    }
}
#[doc = "ASSIST_DEBUG_LOG_MEM_FULL_FLAG_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`log_mem_full_flag::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`log_mem_full_flag::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct LogMemFullFlagSpec;
impl crate::RegisterSpec for LogMemFullFlagSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`log_mem_full_flag::R`](R) reader structure"]
impl crate::Readable for LogMemFullFlagSpec {}
#[doc = "`write(|w| ..)` method takes [`log_mem_full_flag::W`](W) writer structure"]
impl crate::Writable for LogMemFullFlagSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets LOG_MEM_FULL_FLAG to value 0"]
impl crate::Resettable for LogMemFullFlagSpec {}
