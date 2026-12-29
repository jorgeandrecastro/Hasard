#[doc = "Register `LOG_DATA_MASK` reader"]
pub type R = crate::R<LogDataMaskSpec>;
#[doc = "Register `LOG_DATA_MASK` writer"]
pub type W = crate::W<LogDataMaskSpec>;
#[doc = "Field `LOG_DATA_SIZE` reader - reg_log_data_size"]
pub type LogDataSizeR = crate::FieldReader<u16>;
#[doc = "Field `LOG_DATA_SIZE` writer - reg_log_data_size"]
pub type LogDataSizeW<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
impl R {
    #[doc = "Bits 0:15 - reg_log_data_size"]
    #[inline(always)]
    pub fn log_data_size(&self) -> LogDataSizeR {
        LogDataSizeR::new((self.bits & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15 - reg_log_data_size"]
    #[inline(always)]
    pub fn log_data_size(&mut self) -> LogDataSizeW<'_, LogDataMaskSpec> {
        LogDataSizeW::new(self, 0)
    }
}
#[doc = "ASSIST_DEBUG_LOG_DATA_MASK_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`log_data_mask::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`log_data_mask::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct LogDataMaskSpec;
impl crate::RegisterSpec for LogDataMaskSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`log_data_mask::R`](R) reader structure"]
impl crate::Readable for LogDataMaskSpec {}
#[doc = "`write(|w| ..)` method takes [`log_data_mask::W`](W) writer structure"]
impl crate::Writable for LogDataMaskSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets LOG_DATA_MASK to value 0"]
impl crate::Resettable for LogDataMaskSpec {}
