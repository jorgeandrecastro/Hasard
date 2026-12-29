#[doc = "Register `LOG_MAX` reader"]
pub type R = crate::R<LogMaxSpec>;
#[doc = "Register `LOG_MAX` writer"]
pub type W = crate::W<LogMaxSpec>;
#[doc = "Field `LOG_MAX` reader - reg_log_max"]
pub type LogMaxR = crate::FieldReader<u32>;
#[doc = "Field `LOG_MAX` writer - reg_log_max"]
pub type LogMaxW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - reg_log_max"]
    #[inline(always)]
    pub fn log_max(&self) -> LogMaxR {
        LogMaxR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - reg_log_max"]
    #[inline(always)]
    pub fn log_max(&mut self) -> LogMaxW<'_, LogMaxSpec> {
        LogMaxW::new(self, 0)
    }
}
#[doc = "ASSIST_DEBUG_LOG_MAX_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`log_max::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`log_max::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct LogMaxSpec;
impl crate::RegisterSpec for LogMaxSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`log_max::R`](R) reader structure"]
impl crate::Readable for LogMaxSpec {}
#[doc = "`write(|w| ..)` method takes [`log_max::W`](W) writer structure"]
impl crate::Writable for LogMaxSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets LOG_MAX to value 0"]
impl crate::Resettable for LogMaxSpec {}
