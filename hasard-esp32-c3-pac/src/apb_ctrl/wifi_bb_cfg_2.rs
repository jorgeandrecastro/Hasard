#[doc = "Register `WIFI_BB_CFG_2` reader"]
pub type R = crate::R<WifiBbCfg2Spec>;
#[doc = "Register `WIFI_BB_CFG_2` writer"]
pub type W = crate::W<WifiBbCfg2Spec>;
#[doc = "Field `WIFI_BB_CFG_2` reader - reg_wifi_bb_cfg_2"]
pub type WifiBbCfg2R = crate::FieldReader<u32>;
#[doc = "Field `WIFI_BB_CFG_2` writer - reg_wifi_bb_cfg_2"]
pub type WifiBbCfg2W<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - reg_wifi_bb_cfg_2"]
    #[inline(always)]
    pub fn wifi_bb_cfg_2(&self) -> WifiBbCfg2R {
        WifiBbCfg2R::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - reg_wifi_bb_cfg_2"]
    #[inline(always)]
    pub fn wifi_bb_cfg_2(&mut self) -> WifiBbCfg2W<'_, WifiBbCfg2Spec> {
        WifiBbCfg2W::new(self, 0)
    }
}
#[doc = "APB_CTRL_WIFI_BB_CFG_2_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`wifi_bb_cfg_2::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wifi_bb_cfg_2::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct WifiBbCfg2Spec;
impl crate::RegisterSpec for WifiBbCfg2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`wifi_bb_cfg_2::R`](R) reader structure"]
impl crate::Readable for WifiBbCfg2Spec {}
#[doc = "`write(|w| ..)` method takes [`wifi_bb_cfg_2::W`](W) writer structure"]
impl crate::Writable for WifiBbCfg2Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets WIFI_BB_CFG_2 to value 0"]
impl crate::Resettable for WifiBbCfg2Spec {}
