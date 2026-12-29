#[doc = "Register `SYSCLK_CONF` reader"]
pub type R = crate::R<SysclkConfSpec>;
#[doc = "Register `SYSCLK_CONF` writer"]
pub type W = crate::W<SysclkConfSpec>;
#[doc = "Field `PRE_DIV_CNT` reader - reg_pre_div_cnt"]
pub type PreDivCntR = crate::FieldReader<u16>;
#[doc = "Field `PRE_DIV_CNT` writer - reg_pre_div_cnt"]
pub type PreDivCntW<'a, REG> = crate::FieldWriter<'a, REG, 10, u16>;
#[doc = "Field `SOC_CLK_SEL` reader - reg_soc_clk_sel"]
pub type SocClkSelR = crate::FieldReader;
#[doc = "Field `SOC_CLK_SEL` writer - reg_soc_clk_sel"]
pub type SocClkSelW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `CLK_XTAL_FREQ` reader - reg_clk_xtal_freq"]
pub type ClkXtalFreqR = crate::FieldReader;
#[doc = "Field `CLK_DIV_EN` reader - reg_clk_div_en"]
pub type ClkDivEnR = crate::BitReader;
impl R {
    #[doc = "Bits 0:9 - reg_pre_div_cnt"]
    #[inline(always)]
    pub fn pre_div_cnt(&self) -> PreDivCntR {
        PreDivCntR::new((self.bits & 0x03ff) as u16)
    }
    #[doc = "Bits 10:11 - reg_soc_clk_sel"]
    #[inline(always)]
    pub fn soc_clk_sel(&self) -> SocClkSelR {
        SocClkSelR::new(((self.bits >> 10) & 3) as u8)
    }
    #[doc = "Bits 12:18 - reg_clk_xtal_freq"]
    #[inline(always)]
    pub fn clk_xtal_freq(&self) -> ClkXtalFreqR {
        ClkXtalFreqR::new(((self.bits >> 12) & 0x7f) as u8)
    }
    #[doc = "Bit 19 - reg_clk_div_en"]
    #[inline(always)]
    pub fn clk_div_en(&self) -> ClkDivEnR {
        ClkDivEnR::new(((self.bits >> 19) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:9 - reg_pre_div_cnt"]
    #[inline(always)]
    pub fn pre_div_cnt(&mut self) -> PreDivCntW<'_, SysclkConfSpec> {
        PreDivCntW::new(self, 0)
    }
    #[doc = "Bits 10:11 - reg_soc_clk_sel"]
    #[inline(always)]
    pub fn soc_clk_sel(&mut self) -> SocClkSelW<'_, SysclkConfSpec> {
        SocClkSelW::new(self, 10)
    }
}
#[doc = "system clock config register\n\nYou can [`read`](crate::Reg::read) this register and get [`sysclk_conf::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`sysclk_conf::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SysclkConfSpec;
impl crate::RegisterSpec for SysclkConfSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`sysclk_conf::R`](R) reader structure"]
impl crate::Readable for SysclkConfSpec {}
#[doc = "`write(|w| ..)` method takes [`sysclk_conf::W`](W) writer structure"]
impl crate::Writable for SysclkConfSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets SYSCLK_CONF to value 0x01"]
impl crate::Resettable for SysclkConfSpec {
    const RESET_VALUE: u32 = 0x01;
}
