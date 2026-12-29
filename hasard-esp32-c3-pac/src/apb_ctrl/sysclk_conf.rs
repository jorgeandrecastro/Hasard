#[doc = "Register `SYSCLK_CONF` reader"]
pub type R = crate::R<SysclkConfSpec>;
#[doc = "Register `SYSCLK_CONF` writer"]
pub type W = crate::W<SysclkConfSpec>;
#[doc = "Field `PRE_DIV_CNT` reader - reg_pre_div_cnt"]
pub type PreDivCntR = crate::FieldReader<u16>;
#[doc = "Field `PRE_DIV_CNT` writer - reg_pre_div_cnt"]
pub type PreDivCntW<'a, REG> = crate::FieldWriter<'a, REG, 10, u16>;
#[doc = "Field `CLK_320M_EN` reader - reg_clk_320m_en"]
pub type Clk320mEnR = crate::BitReader;
#[doc = "Field `CLK_320M_EN` writer - reg_clk_320m_en"]
pub type Clk320mEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CLK_EN` reader - reg_clk_en"]
pub type ClkEnR = crate::BitReader;
#[doc = "Field `CLK_EN` writer - reg_clk_en"]
pub type ClkEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `RST_TICK_CNT` reader - reg_rst_tick_cnt"]
pub type RstTickCntR = crate::BitReader;
#[doc = "Field `RST_TICK_CNT` writer - reg_rst_tick_cnt"]
pub type RstTickCntW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:9 - reg_pre_div_cnt"]
    #[inline(always)]
    pub fn pre_div_cnt(&self) -> PreDivCntR {
        PreDivCntR::new((self.bits & 0x03ff) as u16)
    }
    #[doc = "Bit 10 - reg_clk_320m_en"]
    #[inline(always)]
    pub fn clk_320m_en(&self) -> Clk320mEnR {
        Clk320mEnR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - reg_clk_en"]
    #[inline(always)]
    pub fn clk_en(&self) -> ClkEnR {
        ClkEnR::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - reg_rst_tick_cnt"]
    #[inline(always)]
    pub fn rst_tick_cnt(&self) -> RstTickCntR {
        RstTickCntR::new(((self.bits >> 12) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:9 - reg_pre_div_cnt"]
    #[inline(always)]
    pub fn pre_div_cnt(&mut self) -> PreDivCntW<'_, SysclkConfSpec> {
        PreDivCntW::new(self, 0)
    }
    #[doc = "Bit 10 - reg_clk_320m_en"]
    #[inline(always)]
    pub fn clk_320m_en(&mut self) -> Clk320mEnW<'_, SysclkConfSpec> {
        Clk320mEnW::new(self, 10)
    }
    #[doc = "Bit 11 - reg_clk_en"]
    #[inline(always)]
    pub fn clk_en(&mut self) -> ClkEnW<'_, SysclkConfSpec> {
        ClkEnW::new(self, 11)
    }
    #[doc = "Bit 12 - reg_rst_tick_cnt"]
    #[inline(always)]
    pub fn rst_tick_cnt(&mut self) -> RstTickCntW<'_, SysclkConfSpec> {
        RstTickCntW::new(self, 12)
    }
}
#[doc = "APB_CTRL_SYSCLK_CONF_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`sysclk_conf::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`sysclk_conf::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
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
