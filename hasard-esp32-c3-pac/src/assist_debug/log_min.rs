#[doc = "Register `LOG_MIN` reader"]
pub type R = crate::R<LogMinSpec>;
#[doc = "Register `LOG_MIN` writer"]
pub type W = crate::W<LogMinSpec>;
#[doc = "Field `LOG_MIN` reader - reg_log_min"]
pub type LogMinR = crate::FieldReader<u32>;
#[doc = "Field `LOG_MIN` writer - reg_log_min"]
pub type LogMinW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - reg_log_min"]
    #[inline(always)]
    pub fn log_min(&self) -> LogMinR {
        LogMinR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - reg_log_min"]
    #[inline(always)]
    pub fn log_min(&mut self) -> LogMinW<'_, LogMinSpec> {
        LogMinW::new(self, 0)
    }
}
#[doc = "ASSIST_DEBUG_LOG_MIN_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`log_min::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`log_min::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct LogMinSpec;
impl crate::RegisterSpec for LogMinSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`log_min::R`](R) reader structure"]
impl crate::Readable for LogMinSpec {}
#[doc = "`write(|w| ..)` method takes [`log_min::W`](W) writer structure"]
impl crate::Writable for LogMinSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets LOG_MIN to value 0"]
impl crate::Resettable for LogMinSpec {}
