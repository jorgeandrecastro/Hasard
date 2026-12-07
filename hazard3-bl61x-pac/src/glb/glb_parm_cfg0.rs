#[doc = "Register `glb_parm_cfg0` reader"]
pub type R = crate::R<GlbParmCfg0Spec>;
#[doc = "Register `glb_parm_cfg0` writer"]
pub type W = crate::W<GlbParmCfg0Spec>;
#[doc = "Field `uart_swap_set` reader - "]
pub type UartSwapSetR = crate::FieldReader;
#[doc = "Field `uart_swap_set` writer - "]
pub type UartSwapSetW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `swap_sflash_io_3_io_0` reader - "]
pub type SwapSflashIo3Io0R = crate::BitReader;
#[doc = "Field `swap_sflash_io_3_io_0` writer - "]
pub type SwapSflashIo3Io0W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `sel_embedded_sflash` reader - "]
pub type SelEmbeddedSflashR = crate::BitReader;
#[doc = "Field `sel_embedded_sflash` writer - "]
pub type SelEmbeddedSflashW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `swap_sflash_io_2_cs` reader - "]
pub type SwapSflashIo2CsR = crate::BitReader;
#[doc = "Field `swap_sflash_io_2_cs` writer - "]
pub type SwapSflashIo2CsW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `swap_sflash2_io_3_io_0` reader - "]
pub type SwapSflash2Io3Io0R = crate::BitReader;
#[doc = "Field `swap_sflash2_io_3_io_0` writer - "]
pub type SwapSflash2Io3Io0W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_spi_0_master_mode` reader - "]
pub type RegSpi0MasterModeR = crate::BitReader;
#[doc = "Field `reg_spi_0_master_mode` writer - "]
pub type RegSpi0MasterModeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_spi_0_swap` reader - "]
pub type RegSpi0SwapR = crate::BitReader;
#[doc = "Field `reg_spi_0_swap` writer - "]
pub type RegSpi0SwapW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ant_switch_sel` reader - "]
pub type AntSwitchSelR = crate::BitReader;
#[doc = "Field `ant_switch_sel` writer - "]
pub type AntSwitchSelW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `p3_cci_use_io_10_13` reader - "]
pub type P3CciUseIo10_13R = crate::BitReader;
#[doc = "Field `p3_cci_use_io_10_13` writer - "]
pub type P3CciUseIo10_13W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `audio_test_mode` reader - "]
pub type AudioTestModeR = crate::BitReader;
#[doc = "Field `audio_test_mode` writer - "]
pub type AudioTestModeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `sel_rf_audio_test` reader - "]
pub type SelRfAudioTestR = crate::FieldReader;
#[doc = "Field `sel_rf_audio_test` writer - "]
pub type SelRfAudioTestW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bits 2:5"]
    #[inline(always)]
    pub fn uart_swap_set(&self) -> UartSwapSetR {
        UartSwapSetR::new(((self.bits >> 2) & 0x0f) as u8)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn swap_sflash_io_3_io_0(&self) -> SwapSflashIo3Io0R {
        SwapSflashIo3Io0R::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn sel_embedded_sflash(&self) -> SelEmbeddedSflashR {
        SelEmbeddedSflashR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn swap_sflash_io_2_cs(&self) -> SwapSflashIo2CsR {
        SwapSflashIo2CsR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn swap_sflash2_io_3_io_0(&self) -> SwapSflash2Io3Io0R {
        SwapSflash2Io3Io0R::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn reg_spi_0_master_mode(&self) -> RegSpi0MasterModeR {
        RegSpi0MasterModeR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn reg_spi_0_swap(&self) -> RegSpi0SwapR {
        RegSpi0SwapR::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn ant_switch_sel(&self) -> AntSwitchSelR {
        AntSwitchSelR::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 19"]
    #[inline(always)]
    pub fn p3_cci_use_io_10_13(&self) -> P3CciUseIo10_13R {
        P3CciUseIo10_13R::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 29"]
    #[inline(always)]
    pub fn audio_test_mode(&self) -> AudioTestModeR {
        AudioTestModeR::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bits 30:31"]
    #[inline(always)]
    pub fn sel_rf_audio_test(&self) -> SelRfAudioTestR {
        SelRfAudioTestR::new(((self.bits >> 30) & 3) as u8)
    }
}
impl W {
    #[doc = "Bits 2:5"]
    #[inline(always)]
    pub fn uart_swap_set(&mut self) -> UartSwapSetW<'_, GlbParmCfg0Spec> {
        UartSwapSetW::new(self, 2)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn swap_sflash_io_3_io_0(&mut self) -> SwapSflashIo3Io0W<'_, GlbParmCfg0Spec> {
        SwapSflashIo3Io0W::new(self, 8)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn sel_embedded_sflash(&mut self) -> SelEmbeddedSflashW<'_, GlbParmCfg0Spec> {
        SelEmbeddedSflashW::new(self, 9)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn swap_sflash_io_2_cs(&mut self) -> SwapSflashIo2CsW<'_, GlbParmCfg0Spec> {
        SwapSflashIo2CsW::new(self, 10)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn swap_sflash2_io_3_io_0(&mut self) -> SwapSflash2Io3Io0W<'_, GlbParmCfg0Spec> {
        SwapSflash2Io3Io0W::new(self, 11)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn reg_spi_0_master_mode(&mut self) -> RegSpi0MasterModeW<'_, GlbParmCfg0Spec> {
        RegSpi0MasterModeW::new(self, 12)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn reg_spi_0_swap(&mut self) -> RegSpi0SwapW<'_, GlbParmCfg0Spec> {
        RegSpi0SwapW::new(self, 13)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn ant_switch_sel(&mut self) -> AntSwitchSelW<'_, GlbParmCfg0Spec> {
        AntSwitchSelW::new(self, 15)
    }
    #[doc = "Bit 19"]
    #[inline(always)]
    pub fn p3_cci_use_io_10_13(&mut self) -> P3CciUseIo10_13W<'_, GlbParmCfg0Spec> {
        P3CciUseIo10_13W::new(self, 19)
    }
    #[doc = "Bit 29"]
    #[inline(always)]
    pub fn audio_test_mode(&mut self) -> AudioTestModeW<'_, GlbParmCfg0Spec> {
        AudioTestModeW::new(self, 29)
    }
    #[doc = "Bits 30:31"]
    #[inline(always)]
    pub fn sel_rf_audio_test(&mut self) -> SelRfAudioTestW<'_, GlbParmCfg0Spec> {
        SelRfAudioTestW::new(self, 30)
    }
}
#[doc = "glb_parm_cfg0 register\n\nYou can [`read`](crate::Reg::read) this register and get [`glb_parm_cfg0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`glb_parm_cfg0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GlbParmCfg0Spec;
impl crate::RegisterSpec for GlbParmCfg0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`glb_parm_cfg0::R`](R) reader structure"]
impl crate::Readable for GlbParmCfg0Spec {}
#[doc = "`write(|w| ..)` method takes [`glb_parm_cfg0::W`](W) writer structure"]
impl crate::Writable for GlbParmCfg0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets glb_parm_cfg0 to value 0x0b00"]
impl crate::Resettable for GlbParmCfg0Spec {
    const RESET_VALUE: u32 = 0x0b00;
}
