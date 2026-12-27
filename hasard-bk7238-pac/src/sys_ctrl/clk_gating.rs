#[doc = "Register `clk_gating` reader"]
pub type R = crate::R<ClkGatingSpec>;
#[doc = "Register `clk_gating` writer"]
pub type W = crate::W<ClkGatingSpec>;
#[doc = "Field `mac_mpif_clkgating_bit` reader - "]
pub type MacMpifClkgatingBitR = crate::BitReader;
#[doc = "Field `mac_mpif_clkgating_bit` writer - "]
pub type MacMpifClkgatingBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `mac_wt_clkgating_bit` reader - "]
pub type MacWtClkgatingBitR = crate::BitReader;
#[doc = "Field `mac_wt_clkgating_bit` writer - "]
pub type MacWtClkgatingBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `mac_core_rx_clkgating_bit` reader - "]
pub type MacCoreRxClkgatingBitR = crate::BitReader;
#[doc = "Field `mac_core_rx_clkgating_bit` writer - "]
pub type MacCoreRxClkgatingBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `mac_core_tx_clkgating_bit` reader - "]
pub type MacCoreTxClkgatingBitR = crate::BitReader;
#[doc = "Field `mac_core_tx_clkgating_bit` writer - "]
pub type MacCoreTxClkgatingBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `mac_crypt_clkgating_bit` reader - "]
pub type MacCryptClkgatingBitR = crate::BitReader;
#[doc = "Field `mac_crypt_clkgating_bit` writer - "]
pub type MacCryptClkgatingBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `mac_pri_clkgating_bit` reader - "]
pub type MacPriClkgatingBitR = crate::BitReader;
#[doc = "Field `mac_pri_clkgating_bit` writer - "]
pub type MacPriClkgatingBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `mac_pi_tx_clkgating_bit` reader - "]
pub type MacPiTxClkgatingBitR = crate::BitReader;
#[doc = "Field `mac_pi_tx_clkgating_bit` writer - "]
pub type MacPiTxClkgatingBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `mac_pi_rx_clkgating_bit` reader - "]
pub type MacPiRxClkgatingBitR = crate::BitReader;
#[doc = "Field `mac_pi_rx_clkgating_bit` writer - "]
pub type MacPiRxClkgatingBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `mac_pi_clkgating_bit` reader - "]
pub type MacPiClkgatingBitR = crate::BitReader;
#[doc = "Field `mac_pi_clkgating_bit` writer - "]
pub type MacPiClkgatingBitW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn mac_mpif_clkgating_bit(&self) -> MacMpifClkgatingBitR {
        MacMpifClkgatingBitR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn mac_wt_clkgating_bit(&self) -> MacWtClkgatingBitR {
        MacWtClkgatingBitR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn mac_core_rx_clkgating_bit(&self) -> MacCoreRxClkgatingBitR {
        MacCoreRxClkgatingBitR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn mac_core_tx_clkgating_bit(&self) -> MacCoreTxClkgatingBitR {
        MacCoreTxClkgatingBitR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn mac_crypt_clkgating_bit(&self) -> MacCryptClkgatingBitR {
        MacCryptClkgatingBitR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn mac_pri_clkgating_bit(&self) -> MacPriClkgatingBitR {
        MacPriClkgatingBitR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn mac_pi_tx_clkgating_bit(&self) -> MacPiTxClkgatingBitR {
        MacPiTxClkgatingBitR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn mac_pi_rx_clkgating_bit(&self) -> MacPiRxClkgatingBitR {
        MacPiRxClkgatingBitR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn mac_pi_clkgating_bit(&self) -> MacPiClkgatingBitR {
        MacPiClkgatingBitR::new(((self.bits >> 8) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn mac_mpif_clkgating_bit(&mut self) -> MacMpifClkgatingBitW<'_, ClkGatingSpec> {
        MacMpifClkgatingBitW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn mac_wt_clkgating_bit(&mut self) -> MacWtClkgatingBitW<'_, ClkGatingSpec> {
        MacWtClkgatingBitW::new(self, 1)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn mac_core_rx_clkgating_bit(&mut self) -> MacCoreRxClkgatingBitW<'_, ClkGatingSpec> {
        MacCoreRxClkgatingBitW::new(self, 2)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn mac_core_tx_clkgating_bit(&mut self) -> MacCoreTxClkgatingBitW<'_, ClkGatingSpec> {
        MacCoreTxClkgatingBitW::new(self, 3)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn mac_crypt_clkgating_bit(&mut self) -> MacCryptClkgatingBitW<'_, ClkGatingSpec> {
        MacCryptClkgatingBitW::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn mac_pri_clkgating_bit(&mut self) -> MacPriClkgatingBitW<'_, ClkGatingSpec> {
        MacPriClkgatingBitW::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn mac_pi_tx_clkgating_bit(&mut self) -> MacPiTxClkgatingBitW<'_, ClkGatingSpec> {
        MacPiTxClkgatingBitW::new(self, 6)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn mac_pi_rx_clkgating_bit(&mut self) -> MacPiRxClkgatingBitW<'_, ClkGatingSpec> {
        MacPiRxClkgatingBitW::new(self, 7)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn mac_pi_clkgating_bit(&mut self) -> MacPiClkgatingBitW<'_, ClkGatingSpec> {
        MacPiClkgatingBitW::new(self, 8)
    }
}
#[doc = "clk_gating register\n\nYou can [`read`](crate::Reg::read) this register and get [`clk_gating::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`clk_gating::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ClkGatingSpec;
impl crate::RegisterSpec for ClkGatingSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`clk_gating::R`](R) reader structure"]
impl crate::Readable for ClkGatingSpec {}
#[doc = "`write(|w| ..)` method takes [`clk_gating::W`](W) writer structure"]
impl crate::Writable for ClkGatingSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets clk_gating to value 0"]
impl crate::Resettable for ClkGatingSpec {}
