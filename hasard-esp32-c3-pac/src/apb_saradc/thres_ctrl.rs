#[doc = "Register `THRES_CTRL` reader"]
pub type R = crate::R<ThresCtrlSpec>;
#[doc = "Register `THRES_CTRL` writer"]
pub type W = crate::W<ThresCtrlSpec>;
#[doc = "Field `APB_SARADC_THRES_ALL_EN` reader - enable thres to all channel"]
pub type ApbSaradcThresAllEnR = crate::BitReader;
#[doc = "Field `APB_SARADC_THRES_ALL_EN` writer - enable thres to all channel"]
pub type ApbSaradcThresAllEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `APB_SARADC_THRES1_EN` reader - enable thres1"]
pub type ApbSaradcThres1EnR = crate::BitReader;
#[doc = "Field `APB_SARADC_THRES1_EN` writer - enable thres1"]
pub type ApbSaradcThres1EnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `APB_SARADC_THRES0_EN` reader - enable thres0"]
pub type ApbSaradcThres0EnR = crate::BitReader;
#[doc = "Field `APB_SARADC_THRES0_EN` writer - enable thres0"]
pub type ApbSaradcThres0EnW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 27 - enable thres to all channel"]
    #[inline(always)]
    pub fn apb_saradc_thres_all_en(&self) -> ApbSaradcThresAllEnR {
        ApbSaradcThresAllEnR::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 30 - enable thres1"]
    #[inline(always)]
    pub fn apb_saradc_thres1_en(&self) -> ApbSaradcThres1EnR {
        ApbSaradcThres1EnR::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - enable thres0"]
    #[inline(always)]
    pub fn apb_saradc_thres0_en(&self) -> ApbSaradcThres0EnR {
        ApbSaradcThres0EnR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 27 - enable thres to all channel"]
    #[inline(always)]
    pub fn apb_saradc_thres_all_en(&mut self) -> ApbSaradcThresAllEnW<'_, ThresCtrlSpec> {
        ApbSaradcThresAllEnW::new(self, 27)
    }
    #[doc = "Bit 30 - enable thres1"]
    #[inline(always)]
    pub fn apb_saradc_thres1_en(&mut self) -> ApbSaradcThres1EnW<'_, ThresCtrlSpec> {
        ApbSaradcThres1EnW::new(self, 30)
    }
    #[doc = "Bit 31 - enable thres0"]
    #[inline(always)]
    pub fn apb_saradc_thres0_en(&mut self) -> ApbSaradcThres0EnW<'_, ThresCtrlSpec> {
        ApbSaradcThres0EnW::new(self, 31)
    }
}
#[doc = "digital saradc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`thres_ctrl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`thres_ctrl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ThresCtrlSpec;
impl crate::RegisterSpec for ThresCtrlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`thres_ctrl::R`](R) reader structure"]
impl crate::Readable for ThresCtrlSpec {}
#[doc = "`write(|w| ..)` method takes [`thres_ctrl::W`](W) writer structure"]
impl crate::Writable for ThresCtrlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets THRES_CTRL to value 0"]
impl crate::Resettable for ThresCtrlSpec {}
