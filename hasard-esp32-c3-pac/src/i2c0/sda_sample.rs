#[doc = "Register `SDA_SAMPLE` reader"]
pub type R = crate::R<SdaSampleSpec>;
#[doc = "Register `SDA_SAMPLE` writer"]
pub type W = crate::W<SdaSampleSpec>;
#[doc = "Field `TIME` reader - reg_sda_sample_time"]
pub type TimeR = crate::FieldReader<u16>;
#[doc = "Field `TIME` writer - reg_sda_sample_time"]
pub type TimeW<'a, REG> = crate::FieldWriter<'a, REG, 9, u16>;
impl R {
    #[doc = "Bits 0:8 - reg_sda_sample_time"]
    #[inline(always)]
    pub fn time(&self) -> TimeR {
        TimeR::new((self.bits & 0x01ff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:8 - reg_sda_sample_time"]
    #[inline(always)]
    pub fn time(&mut self) -> TimeW<'_, SdaSampleSpec> {
        TimeW::new(self, 0)
    }
}
#[doc = "I2C_SDA_SAMPLE_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`sda_sample::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`sda_sample::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SdaSampleSpec;
impl crate::RegisterSpec for SdaSampleSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`sda_sample::R`](R) reader structure"]
impl crate::Readable for SdaSampleSpec {}
#[doc = "`write(|w| ..)` method takes [`sda_sample::W`](W) writer structure"]
impl crate::Writable for SdaSampleSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets SDA_SAMPLE to value 0"]
impl crate::Resettable for SdaSampleSpec {}
