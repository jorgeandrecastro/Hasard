#[doc = "Register `FILTER_CFG` reader"]
pub type R = crate::R<FilterCfgSpec>;
#[doc = "Register `FILTER_CFG` writer"]
pub type W = crate::W<FilterCfgSpec>;
#[doc = "Field `SCL_FILTER_THRES` reader - reg_scl_filter_thres"]
pub type SclFilterThresR = crate::FieldReader;
#[doc = "Field `SCL_FILTER_THRES` writer - reg_scl_filter_thres"]
pub type SclFilterThresW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `SDA_FILTER_THRES` reader - reg_sda_filter_thres"]
pub type SdaFilterThresR = crate::FieldReader;
#[doc = "Field `SDA_FILTER_THRES` writer - reg_sda_filter_thres"]
pub type SdaFilterThresW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `SCL_FILTER_EN` reader - reg_scl_filter_en"]
pub type SclFilterEnR = crate::BitReader;
#[doc = "Field `SCL_FILTER_EN` writer - reg_scl_filter_en"]
pub type SclFilterEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SDA_FILTER_EN` reader - reg_sda_filter_en"]
pub type SdaFilterEnR = crate::BitReader;
#[doc = "Field `SDA_FILTER_EN` writer - reg_sda_filter_en"]
pub type SdaFilterEnW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:3 - reg_scl_filter_thres"]
    #[inline(always)]
    pub fn scl_filter_thres(&self) -> SclFilterThresR {
        SclFilterThresR::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:7 - reg_sda_filter_thres"]
    #[inline(always)]
    pub fn sda_filter_thres(&self) -> SdaFilterThresR {
        SdaFilterThresR::new(((self.bits >> 4) & 0x0f) as u8)
    }
    #[doc = "Bit 8 - reg_scl_filter_en"]
    #[inline(always)]
    pub fn scl_filter_en(&self) -> SclFilterEnR {
        SclFilterEnR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - reg_sda_filter_en"]
    #[inline(always)]
    pub fn sda_filter_en(&self) -> SdaFilterEnR {
        SdaFilterEnR::new(((self.bits >> 9) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:3 - reg_scl_filter_thres"]
    #[inline(always)]
    pub fn scl_filter_thres(&mut self) -> SclFilterThresW<'_, FilterCfgSpec> {
        SclFilterThresW::new(self, 0)
    }
    #[doc = "Bits 4:7 - reg_sda_filter_thres"]
    #[inline(always)]
    pub fn sda_filter_thres(&mut self) -> SdaFilterThresW<'_, FilterCfgSpec> {
        SdaFilterThresW::new(self, 4)
    }
    #[doc = "Bit 8 - reg_scl_filter_en"]
    #[inline(always)]
    pub fn scl_filter_en(&mut self) -> SclFilterEnW<'_, FilterCfgSpec> {
        SclFilterEnW::new(self, 8)
    }
    #[doc = "Bit 9 - reg_sda_filter_en"]
    #[inline(always)]
    pub fn sda_filter_en(&mut self) -> SdaFilterEnW<'_, FilterCfgSpec> {
        SdaFilterEnW::new(self, 9)
    }
}
#[doc = "I2C_FILTER_CFG_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`filter_cfg::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`filter_cfg::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct FilterCfgSpec;
impl crate::RegisterSpec for FilterCfgSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`filter_cfg::R`](R) reader structure"]
impl crate::Readable for FilterCfgSpec {}
#[doc = "`write(|w| ..)` method takes [`filter_cfg::W`](W) writer structure"]
impl crate::Writable for FilterCfgSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets FILTER_CFG to value 0x0300"]
impl crate::Resettable for FilterCfgSpec {
    const RESET_VALUE: u32 = 0x0300;
}
