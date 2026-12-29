#[doc = "Register `LOG_DATA_0` reader"]
pub type R = crate::R<LogData0Spec>;
#[doc = "Register `LOG_DATA_0` writer"]
pub type W = crate::W<LogData0Spec>;
#[doc = "Field `LOG_DATA_0` reader - reg_log_data_0"]
pub type LogData0R = crate::FieldReader<u32>;
#[doc = "Field `LOG_DATA_0` writer - reg_log_data_0"]
pub type LogData0W<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - reg_log_data_0"]
    #[inline(always)]
    pub fn log_data_0(&self) -> LogData0R {
        LogData0R::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - reg_log_data_0"]
    #[inline(always)]
    pub fn log_data_0(&mut self) -> LogData0W<'_, LogData0Spec> {
        LogData0W::new(self, 0)
    }
}
#[doc = "ASSIST_DEBUG_LOG_DATA_0_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`log_data_0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`log_data_0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct LogData0Spec;
impl crate::RegisterSpec for LogData0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`log_data_0::R`](R) reader structure"]
impl crate::Readable for LogData0Spec {}
#[doc = "`write(|w| ..)` method takes [`log_data_0::W`](W) writer structure"]
impl crate::Writable for LogData0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets LOG_DATA_0 to value 0"]
impl crate::Resettable for LogData0Spec {}
