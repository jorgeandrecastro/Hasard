#[doc = "Register `SWD_CONF` reader"]
pub type R = crate::R<SwdConfSpec>;
#[doc = "Register `SWD_CONF` writer"]
pub type W = crate::W<SwdConfSpec>;
#[doc = "Field `SWD_RESET_FLAG` reader - swd reset flag"]
pub type SwdResetFlagR = crate::BitReader;
#[doc = "Field `SWD_FEED_INT` reader - swd interrupt for feeding"]
pub type SwdFeedIntR = crate::BitReader;
#[doc = "Field `SWD_BYPASS_RST` reader - Bypass swd rst"]
pub type SwdBypassRstR = crate::BitReader;
#[doc = "Field `SWD_BYPASS_RST` writer - Bypass swd rst"]
pub type SwdBypassRstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SWD_SIGNAL_WIDTH` reader - adjust signal width send to swd"]
pub type SwdSignalWidthR = crate::FieldReader<u16>;
#[doc = "Field `SWD_SIGNAL_WIDTH` writer - adjust signal width send to swd"]
pub type SwdSignalWidthW<'a, REG> = crate::FieldWriter<'a, REG, 10, u16>;
#[doc = "Field `SWD_RST_FLAG_CLR` writer - reset swd reset flag"]
pub type SwdRstFlagClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SWD_FEED` writer - Sw feed swd"]
pub type SwdFeedW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SWD_DISABLE` reader - disabel SWD"]
pub type SwdDisableR = crate::BitReader;
#[doc = "Field `SWD_DISABLE` writer - disabel SWD"]
pub type SwdDisableW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SWD_AUTO_FEED_EN` reader - automatically feed swd when int comes"]
pub type SwdAutoFeedEnR = crate::BitReader;
#[doc = "Field `SWD_AUTO_FEED_EN` writer - automatically feed swd when int comes"]
pub type SwdAutoFeedEnW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - swd reset flag"]
    #[inline(always)]
    pub fn swd_reset_flag(&self) -> SwdResetFlagR {
        SwdResetFlagR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - swd interrupt for feeding"]
    #[inline(always)]
    pub fn swd_feed_int(&self) -> SwdFeedIntR {
        SwdFeedIntR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 17 - Bypass swd rst"]
    #[inline(always)]
    pub fn swd_bypass_rst(&self) -> SwdBypassRstR {
        SwdBypassRstR::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bits 18:27 - adjust signal width send to swd"]
    #[inline(always)]
    pub fn swd_signal_width(&self) -> SwdSignalWidthR {
        SwdSignalWidthR::new(((self.bits >> 18) & 0x03ff) as u16)
    }
    #[doc = "Bit 30 - disabel SWD"]
    #[inline(always)]
    pub fn swd_disable(&self) -> SwdDisableR {
        SwdDisableR::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - automatically feed swd when int comes"]
    #[inline(always)]
    pub fn swd_auto_feed_en(&self) -> SwdAutoFeedEnR {
        SwdAutoFeedEnR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 17 - Bypass swd rst"]
    #[inline(always)]
    pub fn swd_bypass_rst(&mut self) -> SwdBypassRstW<'_, SwdConfSpec> {
        SwdBypassRstW::new(self, 17)
    }
    #[doc = "Bits 18:27 - adjust signal width send to swd"]
    #[inline(always)]
    pub fn swd_signal_width(&mut self) -> SwdSignalWidthW<'_, SwdConfSpec> {
        SwdSignalWidthW::new(self, 18)
    }
    #[doc = "Bit 28 - reset swd reset flag"]
    #[inline(always)]
    pub fn swd_rst_flag_clr(&mut self) -> SwdRstFlagClrW<'_, SwdConfSpec> {
        SwdRstFlagClrW::new(self, 28)
    }
    #[doc = "Bit 29 - Sw feed swd"]
    #[inline(always)]
    pub fn swd_feed(&mut self) -> SwdFeedW<'_, SwdConfSpec> {
        SwdFeedW::new(self, 29)
    }
    #[doc = "Bit 30 - disabel SWD"]
    #[inline(always)]
    pub fn swd_disable(&mut self) -> SwdDisableW<'_, SwdConfSpec> {
        SwdDisableW::new(self, 30)
    }
    #[doc = "Bit 31 - automatically feed swd when int comes"]
    #[inline(always)]
    pub fn swd_auto_feed_en(&mut self) -> SwdAutoFeedEnW<'_, SwdConfSpec> {
        SwdAutoFeedEnW::new(self, 31)
    }
}
#[doc = "rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`swd_conf::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`swd_conf::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SwdConfSpec;
impl crate::RegisterSpec for SwdConfSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`swd_conf::R`](R) reader structure"]
impl crate::Readable for SwdConfSpec {}
#[doc = "`write(|w| ..)` method takes [`swd_conf::W`](W) writer structure"]
impl crate::Writable for SwdConfSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets SWD_CONF to value 0x04b0_0000"]
impl crate::Resettable for SwdConfSpec {
    const RESET_VALUE: u32 = 0x04b0_0000;
}
