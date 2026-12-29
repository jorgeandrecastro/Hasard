#[doc = "Register `WIFI_BB_CFG` reader"]
pub type R = crate::R<WifiBbCfgSpec>;
#[doc = "Register `WIFI_BB_CFG` writer"]
pub type W = crate::W<WifiBbCfgSpec>;
#[doc = "Field `WIFI_BB_CFG` reader - reg_wifi_bb_cfg"]
pub type WifiBbCfgR = crate::FieldReader<u32>;
#[doc = "Field `WIFI_BB_CFG` writer - reg_wifi_bb_cfg"]
pub type WifiBbCfgW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - reg_wifi_bb_cfg"]
    #[inline(always)]
    pub fn wifi_bb_cfg(&self) -> WifiBbCfgR {
        WifiBbCfgR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - reg_wifi_bb_cfg"]
    #[inline(always)]
    pub fn wifi_bb_cfg(&mut self) -> WifiBbCfgW<'_, WifiBbCfgSpec> {
        WifiBbCfgW::new(self, 0)
    }
}
#[doc = "APB_CTRL_WIFI_BB_CFG_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`wifi_bb_cfg::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wifi_bb_cfg::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct WifiBbCfgSpec;
impl crate::RegisterSpec for WifiBbCfgSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`wifi_bb_cfg::R`](R) reader structure"]
impl crate::Readable for WifiBbCfgSpec {}
#[doc = "`write(|w| ..)` method takes [`wifi_bb_cfg::W`](W) writer structure"]
impl crate::Writable for WifiBbCfgSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets WIFI_BB_CFG to value 0"]
impl crate::Resettable for WifiBbCfgSpec {}
