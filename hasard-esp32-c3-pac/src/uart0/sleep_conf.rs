#[doc = "Register `SLEEP_CONF` reader"]
pub type R = crate::R<SleepConfSpec>;
#[doc = "Register `SLEEP_CONF` writer"]
pub type W = crate::W<SleepConfSpec>;
#[doc = "Field `ACTIVE_THRESHOLD` reader - The uart is activated from light sleeping mode when the input rxd edge changes more times than this register value."]
pub type ActiveThresholdR = crate::FieldReader<u16>;
#[doc = "Field `ACTIVE_THRESHOLD` writer - The uart is activated from light sleeping mode when the input rxd edge changes more times than this register value."]
pub type ActiveThresholdW<'a, REG> = crate::FieldWriter<'a, REG, 10, u16>;
impl R {
    #[doc = "Bits 0:9 - The uart is activated from light sleeping mode when the input rxd edge changes more times than this register value."]
    #[inline(always)]
    pub fn active_threshold(&self) -> ActiveThresholdR {
        ActiveThresholdR::new((self.bits & 0x03ff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:9 - The uart is activated from light sleeping mode when the input rxd edge changes more times than this register value."]
    #[inline(always)]
    pub fn active_threshold(&mut self) -> ActiveThresholdW<'_, SleepConfSpec> {
        ActiveThresholdW::new(self, 0)
    }
}
#[doc = "Sleep-mode configuration\n\nYou can [`read`](crate::Reg::read) this register and get [`sleep_conf::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`sleep_conf::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SleepConfSpec;
impl crate::RegisterSpec for SleepConfSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`sleep_conf::R`](R) reader structure"]
impl crate::Readable for SleepConfSpec {}
#[doc = "`write(|w| ..)` method takes [`sleep_conf::W`](W) writer structure"]
impl crate::Writable for SleepConfSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets SLEEP_CONF to value 0xf0"]
impl crate::Resettable for SleepConfSpec {
    const RESET_VALUE: u32 = 0xf0;
}
