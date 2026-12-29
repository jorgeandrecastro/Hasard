#[doc = "Register `CLK_OUT_EN` reader"]
pub type R = crate::R<ClkOutEnSpec>;
#[doc = "Register `CLK_OUT_EN` writer"]
pub type W = crate::W<ClkOutEnSpec>;
#[doc = "Field `CLK20_OEN` reader - reg_clk20_oen"]
pub type Clk20OenR = crate::BitReader;
#[doc = "Field `CLK20_OEN` writer - reg_clk20_oen"]
pub type Clk20OenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CLK22_OEN` reader - reg_clk22_oen"]
pub type Clk22OenR = crate::BitReader;
#[doc = "Field `CLK22_OEN` writer - reg_clk22_oen"]
pub type Clk22OenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CLK44_OEN` reader - reg_clk44_oen"]
pub type Clk44OenR = crate::BitReader;
#[doc = "Field `CLK44_OEN` writer - reg_clk44_oen"]
pub type Clk44OenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CLK_BB_OEN` reader - reg_clk_bb_oen"]
pub type ClkBbOenR = crate::BitReader;
#[doc = "Field `CLK_BB_OEN` writer - reg_clk_bb_oen"]
pub type ClkBbOenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CLK80_OEN` reader - reg_clk80_oen"]
pub type Clk80OenR = crate::BitReader;
#[doc = "Field `CLK80_OEN` writer - reg_clk80_oen"]
pub type Clk80OenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CLK160_OEN` reader - reg_clk160_oen"]
pub type Clk160OenR = crate::BitReader;
#[doc = "Field `CLK160_OEN` writer - reg_clk160_oen"]
pub type Clk160OenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CLK_320M_OEN` reader - reg_clk_320m_oen"]
pub type Clk320mOenR = crate::BitReader;
#[doc = "Field `CLK_320M_OEN` writer - reg_clk_320m_oen"]
pub type Clk320mOenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CLK_ADC_INF_OEN` reader - reg_clk_adc_inf_oen"]
pub type ClkAdcInfOenR = crate::BitReader;
#[doc = "Field `CLK_ADC_INF_OEN` writer - reg_clk_adc_inf_oen"]
pub type ClkAdcInfOenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CLK_DAC_CPU_OEN` reader - reg_clk_dac_cpu_oen"]
pub type ClkDacCpuOenR = crate::BitReader;
#[doc = "Field `CLK_DAC_CPU_OEN` writer - reg_clk_dac_cpu_oen"]
pub type ClkDacCpuOenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CLK40X_BB_OEN` reader - reg_clk40x_bb_oen"]
pub type Clk40xBbOenR = crate::BitReader;
#[doc = "Field `CLK40X_BB_OEN` writer - reg_clk40x_bb_oen"]
pub type Clk40xBbOenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CLK_XTAL_OEN` reader - reg_clk_xtal_oen"]
pub type ClkXtalOenR = crate::BitReader;
#[doc = "Field `CLK_XTAL_OEN` writer - reg_clk_xtal_oen"]
pub type ClkXtalOenW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - reg_clk20_oen"]
    #[inline(always)]
    pub fn clk20_oen(&self) -> Clk20OenR {
        Clk20OenR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - reg_clk22_oen"]
    #[inline(always)]
    pub fn clk22_oen(&self) -> Clk22OenR {
        Clk22OenR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - reg_clk44_oen"]
    #[inline(always)]
    pub fn clk44_oen(&self) -> Clk44OenR {
        Clk44OenR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - reg_clk_bb_oen"]
    #[inline(always)]
    pub fn clk_bb_oen(&self) -> ClkBbOenR {
        ClkBbOenR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - reg_clk80_oen"]
    #[inline(always)]
    pub fn clk80_oen(&self) -> Clk80OenR {
        Clk80OenR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - reg_clk160_oen"]
    #[inline(always)]
    pub fn clk160_oen(&self) -> Clk160OenR {
        Clk160OenR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - reg_clk_320m_oen"]
    #[inline(always)]
    pub fn clk_320m_oen(&self) -> Clk320mOenR {
        Clk320mOenR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - reg_clk_adc_inf_oen"]
    #[inline(always)]
    pub fn clk_adc_inf_oen(&self) -> ClkAdcInfOenR {
        ClkAdcInfOenR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - reg_clk_dac_cpu_oen"]
    #[inline(always)]
    pub fn clk_dac_cpu_oen(&self) -> ClkDacCpuOenR {
        ClkDacCpuOenR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - reg_clk40x_bb_oen"]
    #[inline(always)]
    pub fn clk40x_bb_oen(&self) -> Clk40xBbOenR {
        Clk40xBbOenR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - reg_clk_xtal_oen"]
    #[inline(always)]
    pub fn clk_xtal_oen(&self) -> ClkXtalOenR {
        ClkXtalOenR::new(((self.bits >> 10) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - reg_clk20_oen"]
    #[inline(always)]
    pub fn clk20_oen(&mut self) -> Clk20OenW<'_, ClkOutEnSpec> {
        Clk20OenW::new(self, 0)
    }
    #[doc = "Bit 1 - reg_clk22_oen"]
    #[inline(always)]
    pub fn clk22_oen(&mut self) -> Clk22OenW<'_, ClkOutEnSpec> {
        Clk22OenW::new(self, 1)
    }
    #[doc = "Bit 2 - reg_clk44_oen"]
    #[inline(always)]
    pub fn clk44_oen(&mut self) -> Clk44OenW<'_, ClkOutEnSpec> {
        Clk44OenW::new(self, 2)
    }
    #[doc = "Bit 3 - reg_clk_bb_oen"]
    #[inline(always)]
    pub fn clk_bb_oen(&mut self) -> ClkBbOenW<'_, ClkOutEnSpec> {
        ClkBbOenW::new(self, 3)
    }
    #[doc = "Bit 4 - reg_clk80_oen"]
    #[inline(always)]
    pub fn clk80_oen(&mut self) -> Clk80OenW<'_, ClkOutEnSpec> {
        Clk80OenW::new(self, 4)
    }
    #[doc = "Bit 5 - reg_clk160_oen"]
    #[inline(always)]
    pub fn clk160_oen(&mut self) -> Clk160OenW<'_, ClkOutEnSpec> {
        Clk160OenW::new(self, 5)
    }
    #[doc = "Bit 6 - reg_clk_320m_oen"]
    #[inline(always)]
    pub fn clk_320m_oen(&mut self) -> Clk320mOenW<'_, ClkOutEnSpec> {
        Clk320mOenW::new(self, 6)
    }
    #[doc = "Bit 7 - reg_clk_adc_inf_oen"]
    #[inline(always)]
    pub fn clk_adc_inf_oen(&mut self) -> ClkAdcInfOenW<'_, ClkOutEnSpec> {
        ClkAdcInfOenW::new(self, 7)
    }
    #[doc = "Bit 8 - reg_clk_dac_cpu_oen"]
    #[inline(always)]
    pub fn clk_dac_cpu_oen(&mut self) -> ClkDacCpuOenW<'_, ClkOutEnSpec> {
        ClkDacCpuOenW::new(self, 8)
    }
    #[doc = "Bit 9 - reg_clk40x_bb_oen"]
    #[inline(always)]
    pub fn clk40x_bb_oen(&mut self) -> Clk40xBbOenW<'_, ClkOutEnSpec> {
        Clk40xBbOenW::new(self, 9)
    }
    #[doc = "Bit 10 - reg_clk_xtal_oen"]
    #[inline(always)]
    pub fn clk_xtal_oen(&mut self) -> ClkXtalOenW<'_, ClkOutEnSpec> {
        ClkXtalOenW::new(self, 10)
    }
}
#[doc = "APB_CTRL_CLK_OUT_EN_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`clk_out_en::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`clk_out_en::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ClkOutEnSpec;
impl crate::RegisterSpec for ClkOutEnSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`clk_out_en::R`](R) reader structure"]
impl crate::Readable for ClkOutEnSpec {}
#[doc = "`write(|w| ..)` method takes [`clk_out_en::W`](W) writer structure"]
impl crate::Writable for ClkOutEnSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CLK_OUT_EN to value 0x07ff"]
impl crate::Resettable for ClkOutEnSpec {
    const RESET_VALUE: u32 = 0x07ff;
}
