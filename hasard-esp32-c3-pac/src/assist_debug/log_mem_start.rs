#[doc = "Register `LOG_MEM_START` reader"]
pub type R = crate::R<LogMemStartSpec>;
#[doc = "Register `LOG_MEM_START` writer"]
pub type W = crate::W<LogMemStartSpec>;
#[doc = "Field `LOG_MEM_START` reader - reg_log_mem_start"]
pub type LogMemStartR = crate::FieldReader<u32>;
#[doc = "Field `LOG_MEM_START` writer - reg_log_mem_start"]
pub type LogMemStartW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - reg_log_mem_start"]
    #[inline(always)]
    pub fn log_mem_start(&self) -> LogMemStartR {
        LogMemStartR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - reg_log_mem_start"]
    #[inline(always)]
    pub fn log_mem_start(&mut self) -> LogMemStartW<'_, LogMemStartSpec> {
        LogMemStartW::new(self, 0)
    }
}
#[doc = "ASSIST_DEBUG_LOG_MEM_START_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`log_mem_start::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`log_mem_start::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct LogMemStartSpec;
impl crate::RegisterSpec for LogMemStartSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`log_mem_start::R`](R) reader structure"]
impl crate::Readable for LogMemStartSpec {}
#[doc = "`write(|w| ..)` method takes [`log_mem_start::W`](W) writer structure"]
impl crate::Writable for LogMemStartSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets LOG_MEM_START to value 0"]
impl crate::Resettable for LogMemStartSpec {}
