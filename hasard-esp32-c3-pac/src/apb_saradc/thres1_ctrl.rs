#[doc = "Register `THRES1_CTRL` reader"]
pub type R = crate::R<Thres1CtrlSpec>;
#[doc = "Register `THRES1_CTRL` writer"]
pub type W = crate::W<Thres1CtrlSpec>;
#[doc = "Field `APB_SARADC_THRES1_CHANNEL` reader - configure thres1 to adc channel"]
pub type ApbSaradcThres1ChannelR = crate::FieldReader;
#[doc = "Field `APB_SARADC_THRES1_CHANNEL` writer - configure thres1 to adc channel"]
pub type ApbSaradcThres1ChannelW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `APB_SARADC_THRES1_HIGH` reader - saradc thres1 monitor thres"]
pub type ApbSaradcThres1HighR = crate::FieldReader<u16>;
#[doc = "Field `APB_SARADC_THRES1_HIGH` writer - saradc thres1 monitor thres"]
pub type ApbSaradcThres1HighW<'a, REG> = crate::FieldWriter<'a, REG, 13, u16>;
#[doc = "Field `APB_SARADC_THRES1_LOW` reader - saradc thres1 monitor thres"]
pub type ApbSaradcThres1LowR = crate::FieldReader<u16>;
#[doc = "Field `APB_SARADC_THRES1_LOW` writer - saradc thres1 monitor thres"]
pub type ApbSaradcThres1LowW<'a, REG> = crate::FieldWriter<'a, REG, 13, u16>;
impl R {
    #[doc = "Bits 0:3 - configure thres1 to adc channel"]
    #[inline(always)]
    pub fn apb_saradc_thres1_channel(&self) -> ApbSaradcThres1ChannelR {
        ApbSaradcThres1ChannelR::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 5:17 - saradc thres1 monitor thres"]
    #[inline(always)]
    pub fn apb_saradc_thres1_high(&self) -> ApbSaradcThres1HighR {
        ApbSaradcThres1HighR::new(((self.bits >> 5) & 0x1fff) as u16)
    }
    #[doc = "Bits 18:30 - saradc thres1 monitor thres"]
    #[inline(always)]
    pub fn apb_saradc_thres1_low(&self) -> ApbSaradcThres1LowR {
        ApbSaradcThres1LowR::new(((self.bits >> 18) & 0x1fff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:3 - configure thres1 to adc channel"]
    #[inline(always)]
    pub fn apb_saradc_thres1_channel(&mut self) -> ApbSaradcThres1ChannelW<'_, Thres1CtrlSpec> {
        ApbSaradcThres1ChannelW::new(self, 0)
    }
    #[doc = "Bits 5:17 - saradc thres1 monitor thres"]
    #[inline(always)]
    pub fn apb_saradc_thres1_high(&mut self) -> ApbSaradcThres1HighW<'_, Thres1CtrlSpec> {
        ApbSaradcThres1HighW::new(self, 5)
    }
    #[doc = "Bits 18:30 - saradc thres1 monitor thres"]
    #[inline(always)]
    pub fn apb_saradc_thres1_low(&mut self) -> ApbSaradcThres1LowW<'_, Thres1CtrlSpec> {
        ApbSaradcThres1LowW::new(self, 18)
    }
}
#[doc = "digital saradc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`thres1_ctrl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`thres1_ctrl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Thres1CtrlSpec;
impl crate::RegisterSpec for Thres1CtrlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`thres1_ctrl::R`](R) reader structure"]
impl crate::Readable for Thres1CtrlSpec {}
#[doc = "`write(|w| ..)` method takes [`thres1_ctrl::W`](W) writer structure"]
impl crate::Writable for Thres1CtrlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets THRES1_CTRL to value 0x0003_ffed"]
impl crate::Resettable for Thres1CtrlSpec {
    const RESET_VALUE: u32 = 0x0003_ffed;
}
