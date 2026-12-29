#[doc = "Register `FLASH_WAITI_CTRL` reader"]
pub type R = crate::R<FlashWaitiCtrlSpec>;
#[doc = "Register `FLASH_WAITI_CTRL` writer"]
pub type W = crate::W<FlashWaitiCtrlSpec>;
#[doc = "Field `WAITI_DUMMY` reader - The dummy phase enable when wait flash idle (RDSR)"]
pub type WaitiDummyR = crate::BitReader;
#[doc = "Field `WAITI_DUMMY` writer - The dummy phase enable when wait flash idle (RDSR)"]
pub type WaitiDummyW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `WAITI_CMD` reader - The command to wait flash idle(RDSR)."]
pub type WaitiCmdR = crate::FieldReader;
#[doc = "Field `WAITI_CMD` writer - The command to wait flash idle(RDSR)."]
pub type WaitiCmdW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `WAITI_DUMMY_CYCLELEN` reader - The dummy cycle length when wait flash idle(RDSR)."]
pub type WaitiDummyCyclelenR = crate::FieldReader;
#[doc = "Field `WAITI_DUMMY_CYCLELEN` writer - The dummy cycle length when wait flash idle(RDSR)."]
pub type WaitiDummyCyclelenW<'a, REG> = crate::FieldWriter<'a, REG, 6>;
impl R {
    #[doc = "Bit 1 - The dummy phase enable when wait flash idle (RDSR)"]
    #[inline(always)]
    pub fn waiti_dummy(&self) -> WaitiDummyR {
        WaitiDummyR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:9 - The command to wait flash idle(RDSR)."]
    #[inline(always)]
    pub fn waiti_cmd(&self) -> WaitiCmdR {
        WaitiCmdR::new(((self.bits >> 2) & 0xff) as u8)
    }
    #[doc = "Bits 10:15 - The dummy cycle length when wait flash idle(RDSR)."]
    #[inline(always)]
    pub fn waiti_dummy_cyclelen(&self) -> WaitiDummyCyclelenR {
        WaitiDummyCyclelenR::new(((self.bits >> 10) & 0x3f) as u8)
    }
}
impl W {
    #[doc = "Bit 1 - The dummy phase enable when wait flash idle (RDSR)"]
    #[inline(always)]
    pub fn waiti_dummy(&mut self) -> WaitiDummyW<'_, FlashWaitiCtrlSpec> {
        WaitiDummyW::new(self, 1)
    }
    #[doc = "Bits 2:9 - The command to wait flash idle(RDSR)."]
    #[inline(always)]
    pub fn waiti_cmd(&mut self) -> WaitiCmdW<'_, FlashWaitiCtrlSpec> {
        WaitiCmdW::new(self, 2)
    }
    #[doc = "Bits 10:15 - The dummy cycle length when wait flash idle(RDSR)."]
    #[inline(always)]
    pub fn waiti_dummy_cyclelen(&mut self) -> WaitiDummyCyclelenW<'_, FlashWaitiCtrlSpec> {
        WaitiDummyCyclelenW::new(self, 10)
    }
}
#[doc = "SPI1 wait idle control register\n\nYou can [`read`](crate::Reg::read) this register and get [`flash_waiti_ctrl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`flash_waiti_ctrl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct FlashWaitiCtrlSpec;
impl crate::RegisterSpec for FlashWaitiCtrlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`flash_waiti_ctrl::R`](R) reader structure"]
impl crate::Readable for FlashWaitiCtrlSpec {}
#[doc = "`write(|w| ..)` method takes [`flash_waiti_ctrl::W`](W) writer structure"]
impl crate::Writable for FlashWaitiCtrlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets FLASH_WAITI_CTRL to value 0x14"]
impl crate::Resettable for FlashWaitiCtrlSpec {
    const RESET_VALUE: u32 = 0x14;
}
