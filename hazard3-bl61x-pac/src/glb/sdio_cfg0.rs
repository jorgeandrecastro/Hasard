#[doc = "Register `sdio_cfg0` reader"]
pub type R = crate::R<SdioCfg0Spec>;
#[doc = "Register `sdio_cfg0` writer"]
pub type W = crate::W<SdioCfg0Spec>;
#[doc = "Field `reg_sdio_int_sys_dis` reader - "]
pub type RegSdioIntSysDisR = crate::BitReader;
#[doc = "Field `reg_sdio_int_sys_dis` writer - "]
pub type RegSdioIntSysDisW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_sd_rst_sd_dis` reader - "]
pub type RegSdRstSdDisR = crate::BitReader;
#[doc = "Field `reg_sd_rst_sd_dis` writer - "]
pub type RegSdRstSdDisW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_sdu_rst_sd_dis` reader - "]
pub type RegSduRstSdDisR = crate::BitReader;
#[doc = "Field `reg_sdu_rst_sd_dis` writer - "]
pub type RegSduRstSdDisW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_sys_rst_sd_en` reader - "]
pub type RegSysRstSdEnR = crate::BitReader;
#[doc = "Field `reg_sys_rst_sd_en` writer - "]
pub type RegSysRstSdEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `sdu_cmdrcvd` reader - "]
pub type SduCmdrcvdR = crate::BitReader;
#[doc = "Field `sdu_clk_switch_ok` reader - "]
pub type SduClkSwitchOkR = crate::BitReader;
#[doc = "Field `sd_pwup` reader - "]
pub type SdPwupR = crate::BitReader;
#[doc = "Field `sdu_dbg` reader - "]
pub type SduDbgR = crate::FieldReader<u16>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_sdio_int_sys_dis(&self) -> RegSdioIntSysDisR {
        RegSdioIntSysDisR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_sd_rst_sd_dis(&self) -> RegSdRstSdDisR {
        RegSdRstSdDisR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn reg_sdu_rst_sd_dis(&self) -> RegSduRstSdDisR {
        RegSduRstSdDisR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn reg_sys_rst_sd_en(&self) -> RegSysRstSdEnR {
        RegSysRstSdEnR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn sdu_cmdrcvd(&self) -> SduCmdrcvdR {
        SduCmdrcvdR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn sdu_clk_switch_ok(&self) -> SduClkSwitchOkR {
        SduClkSwitchOkR::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14"]
    #[inline(always)]
    pub fn sd_pwup(&self) -> SdPwupR {
        SdPwupR::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bits 16:31"]
    #[inline(always)]
    pub fn sdu_dbg(&self) -> SduDbgR {
        SduDbgR::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_sdio_int_sys_dis(&mut self) -> RegSdioIntSysDisW<'_, SdioCfg0Spec> {
        RegSdioIntSysDisW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_sd_rst_sd_dis(&mut self) -> RegSdRstSdDisW<'_, SdioCfg0Spec> {
        RegSdRstSdDisW::new(self, 1)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn reg_sdu_rst_sd_dis(&mut self) -> RegSduRstSdDisW<'_, SdioCfg0Spec> {
        RegSduRstSdDisW::new(self, 2)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn reg_sys_rst_sd_en(&mut self) -> RegSysRstSdEnW<'_, SdioCfg0Spec> {
        RegSysRstSdEnW::new(self, 3)
    }
}
#[doc = "sdio_cfg0 register\n\nYou can [`read`](crate::Reg::read) this register and get [`sdio_cfg0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`sdio_cfg0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SdioCfg0Spec;
impl crate::RegisterSpec for SdioCfg0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`sdio_cfg0::R`](R) reader structure"]
impl crate::Readable for SdioCfg0Spec {}
#[doc = "`write(|w| ..)` method takes [`sdio_cfg0::W`](W) writer structure"]
impl crate::Writable for SdioCfg0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets sdio_cfg0 to value 0"]
impl crate::Resettable for SdioCfg0Spec {}
