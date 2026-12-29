#[doc = "Register `EDMA_CTRL` reader"]
pub type R = crate::R<EdmaCtrlSpec>;
#[doc = "Register `EDMA_CTRL` writer"]
pub type W = crate::W<EdmaCtrlSpec>;
#[doc = "Field `EDMA_CLK_ON` reader - reg_edma_clk_on"]
pub type EdmaClkOnR = crate::BitReader;
#[doc = "Field `EDMA_CLK_ON` writer - reg_edma_clk_on"]
pub type EdmaClkOnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `EDMA_RESET` reader - reg_edma_reset"]
pub type EdmaResetR = crate::BitReader;
#[doc = "Field `EDMA_RESET` writer - reg_edma_reset"]
pub type EdmaResetW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - reg_edma_clk_on"]
    #[inline(always)]
    pub fn edma_clk_on(&self) -> EdmaClkOnR {
        EdmaClkOnR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - reg_edma_reset"]
    #[inline(always)]
    pub fn edma_reset(&self) -> EdmaResetR {
        EdmaResetR::new(((self.bits >> 1) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - reg_edma_clk_on"]
    #[inline(always)]
    pub fn edma_clk_on(&mut self) -> EdmaClkOnW<'_, EdmaCtrlSpec> {
        EdmaClkOnW::new(self, 0)
    }
    #[doc = "Bit 1 - reg_edma_reset"]
    #[inline(always)]
    pub fn edma_reset(&mut self) -> EdmaResetW<'_, EdmaCtrlSpec> {
        EdmaResetW::new(self, 1)
    }
}
#[doc = "EDMA clock and reset register\n\nYou can [`read`](crate::Reg::read) this register and get [`edma_ctrl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`edma_ctrl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct EdmaCtrlSpec;
impl crate::RegisterSpec for EdmaCtrlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`edma_ctrl::R`](R) reader structure"]
impl crate::Readable for EdmaCtrlSpec {}
#[doc = "`write(|w| ..)` method takes [`edma_ctrl::W`](W) writer structure"]
impl crate::Writable for EdmaCtrlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets EDMA_CTRL to value 0x01"]
impl crate::Resettable for EdmaCtrlSpec {
    const RESET_VALUE: u32 = 0x01;
}
