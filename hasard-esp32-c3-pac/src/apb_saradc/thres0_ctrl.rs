#[doc = "Register `THRES0_CTRL` reader"]
pub type R = crate::R<Thres0CtrlSpec>;
#[doc = "Register `THRES0_CTRL` writer"]
pub type W = crate::W<Thres0CtrlSpec>;
#[doc = "Field `APB_SARADC_THRES0_CHANNEL` reader - configure thres0 to adc channel"]
pub type ApbSaradcThres0ChannelR = crate::FieldReader;
#[doc = "Field `APB_SARADC_THRES0_CHANNEL` writer - configure thres0 to adc channel"]
pub type ApbSaradcThres0ChannelW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `APB_SARADC_THRES0_HIGH` reader - saradc thres0 monitor thres"]
pub type ApbSaradcThres0HighR = crate::FieldReader<u16>;
#[doc = "Field `APB_SARADC_THRES0_HIGH` writer - saradc thres0 monitor thres"]
pub type ApbSaradcThres0HighW<'a, REG> = crate::FieldWriter<'a, REG, 13, u16>;
#[doc = "Field `APB_SARADC_THRES0_LOW` reader - saradc thres0 monitor thres"]
pub type ApbSaradcThres0LowR = crate::FieldReader<u16>;
#[doc = "Field `APB_SARADC_THRES0_LOW` writer - saradc thres0 monitor thres"]
pub type ApbSaradcThres0LowW<'a, REG> = crate::FieldWriter<'a, REG, 13, u16>;
impl R {
    #[doc = "Bits 0:3 - configure thres0 to adc channel"]
    #[inline(always)]
    pub fn apb_saradc_thres0_channel(&self) -> ApbSaradcThres0ChannelR {
        ApbSaradcThres0ChannelR::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 5:17 - saradc thres0 monitor thres"]
    #[inline(always)]
    pub fn apb_saradc_thres0_high(&self) -> ApbSaradcThres0HighR {
        ApbSaradcThres0HighR::new(((self.bits >> 5) & 0x1fff) as u16)
    }
    #[doc = "Bits 18:30 - saradc thres0 monitor thres"]
    #[inline(always)]
    pub fn apb_saradc_thres0_low(&self) -> ApbSaradcThres0LowR {
        ApbSaradcThres0LowR::new(((self.bits >> 18) & 0x1fff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:3 - configure thres0 to adc channel"]
    #[inline(always)]
    pub fn apb_saradc_thres0_channel(&mut self) -> ApbSaradcThres0ChannelW<'_, Thres0CtrlSpec> {
        ApbSaradcThres0ChannelW::new(self, 0)
    }
    #[doc = "Bits 5:17 - saradc thres0 monitor thres"]
    #[inline(always)]
    pub fn apb_saradc_thres0_high(&mut self) -> ApbSaradcThres0HighW<'_, Thres0CtrlSpec> {
        ApbSaradcThres0HighW::new(self, 5)
    }
    #[doc = "Bits 18:30 - saradc thres0 monitor thres"]
    #[inline(always)]
    pub fn apb_saradc_thres0_low(&mut self) -> ApbSaradcThres0LowW<'_, Thres0CtrlSpec> {
        ApbSaradcThres0LowW::new(self, 18)
    }
}
#[doc = "digital saradc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`thres0_ctrl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`thres0_ctrl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Thres0CtrlSpec;
impl crate::RegisterSpec for Thres0CtrlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`thres0_ctrl::R`](R) reader structure"]
impl crate::Readable for Thres0CtrlSpec {}
#[doc = "`write(|w| ..)` method takes [`thres0_ctrl::W`](W) writer structure"]
impl crate::Writable for Thres0CtrlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets THRES0_CTRL to value 0x0003_ffed"]
impl crate::Resettable for Thres0CtrlSpec {
    const RESET_VALUE: u32 = 0x0003_ffed;
}
