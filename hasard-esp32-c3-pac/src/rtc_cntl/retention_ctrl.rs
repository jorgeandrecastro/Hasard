#[doc = "Register `RETENTION_CTRL` reader"]
pub type R = crate::R<RetentionCtrlSpec>;
#[doc = "Register `RETENTION_CTRL` writer"]
pub type W = crate::W<RetentionCtrlSpec>;
#[doc = "Field `RETENTION_CLK_SEL` reader - Retention clk sel"]
pub type RetentionClkSelR = crate::BitReader;
#[doc = "Field `RETENTION_CLK_SEL` writer - Retention clk sel"]
pub type RetentionClkSelW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `RETENTION_DONE_WAIT` reader - Retention done wait time"]
pub type RetentionDoneWaitR = crate::FieldReader;
#[doc = "Field `RETENTION_DONE_WAIT` writer - Retention done wait time"]
pub type RetentionDoneWaitW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `RETENTION_CLKOFF_WAIT` reader - Retention clkoff wait time"]
pub type RetentionClkoffWaitR = crate::FieldReader;
#[doc = "Field `RETENTION_CLKOFF_WAIT` writer - Retention clkoff wait time"]
pub type RetentionClkoffWaitW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `RETENTION_EN` reader - enable cpu retention when light sleep"]
pub type RetentionEnR = crate::BitReader;
#[doc = "Field `RETENTION_EN` writer - enable cpu retention when light sleep"]
pub type RetentionEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `RETENTION_WAIT` reader - wait cycles for rention operation"]
pub type RetentionWaitR = crate::FieldReader;
#[doc = "Field `RETENTION_WAIT` writer - wait cycles for rention operation"]
pub type RetentionWaitW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
impl R {
    #[doc = "Bit 18 - Retention clk sel"]
    #[inline(always)]
    pub fn retention_clk_sel(&self) -> RetentionClkSelR {
        RetentionClkSelR::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bits 19:21 - Retention done wait time"]
    #[inline(always)]
    pub fn retention_done_wait(&self) -> RetentionDoneWaitR {
        RetentionDoneWaitR::new(((self.bits >> 19) & 7) as u8)
    }
    #[doc = "Bits 22:25 - Retention clkoff wait time"]
    #[inline(always)]
    pub fn retention_clkoff_wait(&self) -> RetentionClkoffWaitR {
        RetentionClkoffWaitR::new(((self.bits >> 22) & 0x0f) as u8)
    }
    #[doc = "Bit 26 - enable cpu retention when light sleep"]
    #[inline(always)]
    pub fn retention_en(&self) -> RetentionEnR {
        RetentionEnR::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bits 27:31 - wait cycles for rention operation"]
    #[inline(always)]
    pub fn retention_wait(&self) -> RetentionWaitR {
        RetentionWaitR::new(((self.bits >> 27) & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Bit 18 - Retention clk sel"]
    #[inline(always)]
    pub fn retention_clk_sel(&mut self) -> RetentionClkSelW<'_, RetentionCtrlSpec> {
        RetentionClkSelW::new(self, 18)
    }
    #[doc = "Bits 19:21 - Retention done wait time"]
    #[inline(always)]
    pub fn retention_done_wait(&mut self) -> RetentionDoneWaitW<'_, RetentionCtrlSpec> {
        RetentionDoneWaitW::new(self, 19)
    }
    #[doc = "Bits 22:25 - Retention clkoff wait time"]
    #[inline(always)]
    pub fn retention_clkoff_wait(&mut self) -> RetentionClkoffWaitW<'_, RetentionCtrlSpec> {
        RetentionClkoffWaitW::new(self, 22)
    }
    #[doc = "Bit 26 - enable cpu retention when light sleep"]
    #[inline(always)]
    pub fn retention_en(&mut self) -> RetentionEnW<'_, RetentionCtrlSpec> {
        RetentionEnW::new(self, 26)
    }
    #[doc = "Bits 27:31 - wait cycles for rention operation"]
    #[inline(always)]
    pub fn retention_wait(&mut self) -> RetentionWaitW<'_, RetentionCtrlSpec> {
        RetentionWaitW::new(self, 27)
    }
}
#[doc = "rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`retention_ctrl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`retention_ctrl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RetentionCtrlSpec;
impl crate::RegisterSpec for RetentionCtrlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`retention_ctrl::R`](R) reader structure"]
impl crate::Readable for RetentionCtrlSpec {}
#[doc = "`write(|w| ..)` method takes [`retention_ctrl::W`](W) writer structure"]
impl crate::Writable for RetentionCtrlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets RETENTION_CTRL to value 0xa0d0_0000"]
impl crate::Resettable for RetentionCtrlSpec {
    const RESET_VALUE: u32 = 0xa0d0_0000;
}
