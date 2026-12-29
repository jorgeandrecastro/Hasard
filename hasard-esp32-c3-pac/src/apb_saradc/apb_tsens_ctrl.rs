#[doc = "Register `APB_TSENS_CTRL` reader"]
pub type R = crate::R<ApbTsensCtrlSpec>;
#[doc = "Register `APB_TSENS_CTRL` writer"]
pub type W = crate::W<ApbTsensCtrlSpec>;
#[doc = "Field `TSENS_OUT` reader - temperature sensor data out"]
pub type TsensOutR = crate::FieldReader;
#[doc = "Field `TSENS_IN_INV` reader - invert temperature sensor data"]
pub type TsensInInvR = crate::BitReader;
#[doc = "Field `TSENS_IN_INV` writer - invert temperature sensor data"]
pub type TsensInInvW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `TSENS_CLK_DIV` reader - temperature sensor clock divider"]
pub type TsensClkDivR = crate::FieldReader;
#[doc = "Field `TSENS_CLK_DIV` writer - temperature sensor clock divider"]
pub type TsensClkDivW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `TSENS_PU` reader - temperature sensor power up"]
pub type TsensPuR = crate::BitReader;
#[doc = "Field `TSENS_PU` writer - temperature sensor power up"]
pub type TsensPuW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:7 - temperature sensor data out"]
    #[inline(always)]
    pub fn tsens_out(&self) -> TsensOutR {
        TsensOutR::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bit 13 - invert temperature sensor data"]
    #[inline(always)]
    pub fn tsens_in_inv(&self) -> TsensInInvR {
        TsensInInvR::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bits 14:21 - temperature sensor clock divider"]
    #[inline(always)]
    pub fn tsens_clk_div(&self) -> TsensClkDivR {
        TsensClkDivR::new(((self.bits >> 14) & 0xff) as u8)
    }
    #[doc = "Bit 22 - temperature sensor power up"]
    #[inline(always)]
    pub fn tsens_pu(&self) -> TsensPuR {
        TsensPuR::new(((self.bits >> 22) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 13 - invert temperature sensor data"]
    #[inline(always)]
    pub fn tsens_in_inv(&mut self) -> TsensInInvW<'_, ApbTsensCtrlSpec> {
        TsensInInvW::new(self, 13)
    }
    #[doc = "Bits 14:21 - temperature sensor clock divider"]
    #[inline(always)]
    pub fn tsens_clk_div(&mut self) -> TsensClkDivW<'_, ApbTsensCtrlSpec> {
        TsensClkDivW::new(self, 14)
    }
    #[doc = "Bit 22 - temperature sensor power up"]
    #[inline(always)]
    pub fn tsens_pu(&mut self) -> TsensPuW<'_, ApbTsensCtrlSpec> {
        TsensPuW::new(self, 22)
    }
}
#[doc = "digital tsens configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`apb_tsens_ctrl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`apb_tsens_ctrl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ApbTsensCtrlSpec;
impl crate::RegisterSpec for ApbTsensCtrlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`apb_tsens_ctrl::R`](R) reader structure"]
impl crate::Readable for ApbTsensCtrlSpec {}
#[doc = "`write(|w| ..)` method takes [`apb_tsens_ctrl::W`](W) writer structure"]
impl crate::Writable for ApbTsensCtrlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets APB_TSENS_CTRL to value 0x0001_8000"]
impl crate::Resettable for ApbTsensCtrlSpec {
    const RESET_VALUE: u32 = 0x0001_8000;
}
