#[doc = "Register `ONETIME_SAMPLE` reader"]
pub type R = crate::R<OnetimeSampleSpec>;
#[doc = "Register `ONETIME_SAMPLE` writer"]
pub type W = crate::W<OnetimeSampleSpec>;
#[doc = "Field `SARADC_ONETIME_ATTEN` reader - configure onetime atten"]
pub type SaradcOnetimeAttenR = crate::FieldReader;
#[doc = "Field `SARADC_ONETIME_ATTEN` writer - configure onetime atten"]
pub type SaradcOnetimeAttenW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `SARADC_ONETIME_CHANNEL` reader - configure onetime channel"]
pub type SaradcOnetimeChannelR = crate::FieldReader;
#[doc = "Field `SARADC_ONETIME_CHANNEL` writer - configure onetime channel"]
pub type SaradcOnetimeChannelW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `SARADC_ONETIME_START` reader - trigger adc onetime sample"]
pub type SaradcOnetimeStartR = crate::BitReader;
#[doc = "Field `SARADC_ONETIME_START` writer - trigger adc onetime sample"]
pub type SaradcOnetimeStartW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SARADC2_ONETIME_SAMPLE` reader - enable adc2 onetime sample"]
pub type Saradc2OnetimeSampleR = crate::BitReader;
#[doc = "Field `SARADC2_ONETIME_SAMPLE` writer - enable adc2 onetime sample"]
pub type Saradc2OnetimeSampleW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SARADC1_ONETIME_SAMPLE` reader - enable adc1 onetime sample"]
pub type Saradc1OnetimeSampleR = crate::BitReader;
#[doc = "Field `SARADC1_ONETIME_SAMPLE` writer - enable adc1 onetime sample"]
pub type Saradc1OnetimeSampleW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 23:24 - configure onetime atten"]
    #[inline(always)]
    pub fn saradc_onetime_atten(&self) -> SaradcOnetimeAttenR {
        SaradcOnetimeAttenR::new(((self.bits >> 23) & 3) as u8)
    }
    #[doc = "Bits 25:28 - configure onetime channel"]
    #[inline(always)]
    pub fn saradc_onetime_channel(&self) -> SaradcOnetimeChannelR {
        SaradcOnetimeChannelR::new(((self.bits >> 25) & 0x0f) as u8)
    }
    #[doc = "Bit 29 - trigger adc onetime sample"]
    #[inline(always)]
    pub fn saradc_onetime_start(&self) -> SaradcOnetimeStartR {
        SaradcOnetimeStartR::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - enable adc2 onetime sample"]
    #[inline(always)]
    pub fn saradc2_onetime_sample(&self) -> Saradc2OnetimeSampleR {
        Saradc2OnetimeSampleR::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - enable adc1 onetime sample"]
    #[inline(always)]
    pub fn saradc1_onetime_sample(&self) -> Saradc1OnetimeSampleR {
        Saradc1OnetimeSampleR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 23:24 - configure onetime atten"]
    #[inline(always)]
    pub fn saradc_onetime_atten(&mut self) -> SaradcOnetimeAttenW<'_, OnetimeSampleSpec> {
        SaradcOnetimeAttenW::new(self, 23)
    }
    #[doc = "Bits 25:28 - configure onetime channel"]
    #[inline(always)]
    pub fn saradc_onetime_channel(&mut self) -> SaradcOnetimeChannelW<'_, OnetimeSampleSpec> {
        SaradcOnetimeChannelW::new(self, 25)
    }
    #[doc = "Bit 29 - trigger adc onetime sample"]
    #[inline(always)]
    pub fn saradc_onetime_start(&mut self) -> SaradcOnetimeStartW<'_, OnetimeSampleSpec> {
        SaradcOnetimeStartW::new(self, 29)
    }
    #[doc = "Bit 30 - enable adc2 onetime sample"]
    #[inline(always)]
    pub fn saradc2_onetime_sample(&mut self) -> Saradc2OnetimeSampleW<'_, OnetimeSampleSpec> {
        Saradc2OnetimeSampleW::new(self, 30)
    }
    #[doc = "Bit 31 - enable adc1 onetime sample"]
    #[inline(always)]
    pub fn saradc1_onetime_sample(&mut self) -> Saradc1OnetimeSampleW<'_, OnetimeSampleSpec> {
        Saradc1OnetimeSampleW::new(self, 31)
    }
}
#[doc = "digital saradc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`onetime_sample::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`onetime_sample::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct OnetimeSampleSpec;
impl crate::RegisterSpec for OnetimeSampleSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`onetime_sample::R`](R) reader structure"]
impl crate::Readable for OnetimeSampleSpec {}
#[doc = "`write(|w| ..)` method takes [`onetime_sample::W`](W) writer structure"]
impl crate::Writable for OnetimeSampleSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ONETIME_SAMPLE to value 0x1a00_0000"]
impl crate::Resettable for OnetimeSampleSpec {
    const RESET_VALUE: u32 = 0x1a00_0000;
}
