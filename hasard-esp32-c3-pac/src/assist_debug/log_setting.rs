#[doc = "Register `LOG_SETTING` reader"]
pub type R = crate::R<LogSettingSpec>;
#[doc = "Register `LOG_SETTING` writer"]
pub type W = crate::W<LogSettingSpec>;
#[doc = "Field `LOG_ENA` reader - reg_log_ena"]
pub type LogEnaR = crate::FieldReader;
#[doc = "Field `LOG_ENA` writer - reg_log_ena"]
pub type LogEnaW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `LOG_MODE` reader - reg_log_mode"]
pub type LogModeR = crate::FieldReader;
#[doc = "Field `LOG_MODE` writer - reg_log_mode"]
pub type LogModeW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `LOG_MEM_LOOP_ENABLE` reader - reg_log_mem_loop_enable"]
pub type LogMemLoopEnableR = crate::BitReader;
#[doc = "Field `LOG_MEM_LOOP_ENABLE` writer - reg_log_mem_loop_enable"]
pub type LogMemLoopEnableW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:2 - reg_log_ena"]
    #[inline(always)]
    pub fn log_ena(&self) -> LogEnaR {
        LogEnaR::new((self.bits & 7) as u8)
    }
    #[doc = "Bits 3:6 - reg_log_mode"]
    #[inline(always)]
    pub fn log_mode(&self) -> LogModeR {
        LogModeR::new(((self.bits >> 3) & 0x0f) as u8)
    }
    #[doc = "Bit 7 - reg_log_mem_loop_enable"]
    #[inline(always)]
    pub fn log_mem_loop_enable(&self) -> LogMemLoopEnableR {
        LogMemLoopEnableR::new(((self.bits >> 7) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:2 - reg_log_ena"]
    #[inline(always)]
    pub fn log_ena(&mut self) -> LogEnaW<'_, LogSettingSpec> {
        LogEnaW::new(self, 0)
    }
    #[doc = "Bits 3:6 - reg_log_mode"]
    #[inline(always)]
    pub fn log_mode(&mut self) -> LogModeW<'_, LogSettingSpec> {
        LogModeW::new(self, 3)
    }
    #[doc = "Bit 7 - reg_log_mem_loop_enable"]
    #[inline(always)]
    pub fn log_mem_loop_enable(&mut self) -> LogMemLoopEnableW<'_, LogSettingSpec> {
        LogMemLoopEnableW::new(self, 7)
    }
}
#[doc = "ASSIST_DEBUG_LOG_SETTING\n\nYou can [`read`](crate::Reg::read) this register and get [`log_setting::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`log_setting::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct LogSettingSpec;
impl crate::RegisterSpec for LogSettingSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`log_setting::R`](R) reader structure"]
impl crate::Readable for LogSettingSpec {}
#[doc = "`write(|w| ..)` method takes [`log_setting::W`](W) writer structure"]
impl crate::Writable for LogSettingSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets LOG_SETTING to value 0x80"]
impl crate::Resettable for LogSettingSpec {
    const RESET_VALUE: u32 = 0x80;
}
