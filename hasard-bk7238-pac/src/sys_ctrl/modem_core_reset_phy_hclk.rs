#[doc = "Register `modem_core_reset_phy_hclk` reader"]
pub type R = crate::R<ModemCoreResetPhyHclkSpec>;
#[doc = "Register `modem_core_reset_phy_hclk` writer"]
pub type W = crate::W<ModemCoreResetPhyHclkSpec>;
#[doc = "Field `phy_hclk_en_bit` reader - "]
pub type PhyHclkEnBitR = crate::BitReader;
#[doc = "Field `phy_hclk_en_bit` writer - "]
pub type PhyHclkEnBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `mac_hclk_en_bit` reader - "]
pub type MacHclkEnBitR = crate::BitReader;
#[doc = "Field `mac_hclk_en_bit` writer - "]
pub type MacHclkEnBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `modem_core_reset` reader - "]
pub type ModemCoreResetR = crate::FieldReader<u16>;
#[doc = "Field `modem_core_reset` writer - "]
pub type ModemCoreResetW<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn phy_hclk_en_bit(&self) -> PhyHclkEnBitR {
        PhyHclkEnBitR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn mac_hclk_en_bit(&self) -> MacHclkEnBitR {
        MacHclkEnBitR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 16:31"]
    #[inline(always)]
    pub fn modem_core_reset(&self) -> ModemCoreResetR {
        ModemCoreResetR::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn phy_hclk_en_bit(&mut self) -> PhyHclkEnBitW<'_, ModemCoreResetPhyHclkSpec> {
        PhyHclkEnBitW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn mac_hclk_en_bit(&mut self) -> MacHclkEnBitW<'_, ModemCoreResetPhyHclkSpec> {
        MacHclkEnBitW::new(self, 1)
    }
    #[doc = "Bits 16:31"]
    #[inline(always)]
    pub fn modem_core_reset(&mut self) -> ModemCoreResetW<'_, ModemCoreResetPhyHclkSpec> {
        ModemCoreResetW::new(self, 16)
    }
}
#[doc = "modem_core_reset_phy_hclk register\n\nYou can [`read`](crate::Reg::read) this register and get [`modem_core_reset_phy_hclk::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`modem_core_reset_phy_hclk::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ModemCoreResetPhyHclkSpec;
impl crate::RegisterSpec for ModemCoreResetPhyHclkSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`modem_core_reset_phy_hclk::R`](R) reader structure"]
impl crate::Readable for ModemCoreResetPhyHclkSpec {}
#[doc = "`write(|w| ..)` method takes [`modem_core_reset_phy_hclk::W`](W) writer structure"]
impl crate::Writable for ModemCoreResetPhyHclkSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets modem_core_reset_phy_hclk to value 0"]
impl crate::Resettable for ModemCoreResetPhyHclkSpec {}
