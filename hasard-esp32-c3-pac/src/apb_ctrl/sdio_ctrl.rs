#[doc = "Register `SDIO_CTRL` reader"]
pub type R = crate::R<SdioCtrlSpec>;
#[doc = "Register `SDIO_CTRL` writer"]
pub type W = crate::W<SdioCtrlSpec>;
#[doc = "Field `SDIO_WIN_ACCESS_EN` reader - reg_sdio_win_access_en"]
pub type SdioWinAccessEnR = crate::BitReader;
#[doc = "Field `SDIO_WIN_ACCESS_EN` writer - reg_sdio_win_access_en"]
pub type SdioWinAccessEnW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - reg_sdio_win_access_en"]
    #[inline(always)]
    pub fn sdio_win_access_en(&self) -> SdioWinAccessEnR {
        SdioWinAccessEnR::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - reg_sdio_win_access_en"]
    #[inline(always)]
    pub fn sdio_win_access_en(&mut self) -> SdioWinAccessEnW<'_, SdioCtrlSpec> {
        SdioWinAccessEnW::new(self, 0)
    }
}
#[doc = "APB_CTRL_SDIO_CTRL_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`sdio_ctrl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`sdio_ctrl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SdioCtrlSpec;
impl crate::RegisterSpec for SdioCtrlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`sdio_ctrl::R`](R) reader structure"]
impl crate::Readable for SdioCtrlSpec {}
#[doc = "`write(|w| ..)` method takes [`sdio_ctrl::W`](W) writer structure"]
impl crate::Writable for SdioCtrlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets SDIO_CTRL to value 0"]
impl crate::Resettable for SdioCtrlSpec {}
