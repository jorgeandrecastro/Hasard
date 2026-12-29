#[doc = "Register `CLK_CONF` reader"]
pub type R = crate::R<ClkConfSpec>;
#[doc = "Register `CLK_CONF` writer"]
pub type W = crate::W<ClkConfSpec>;
#[doc = "Field `SCLK_DIV_NUM` reader - reg_sclk_div_num"]
pub type SclkDivNumR = crate::FieldReader;
#[doc = "Field `SCLK_DIV_NUM` writer - reg_sclk_div_num"]
pub type SclkDivNumW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `SCLK_DIV_A` reader - reg_sclk_div_a"]
pub type SclkDivAR = crate::FieldReader;
#[doc = "Field `SCLK_DIV_A` writer - reg_sclk_div_a"]
pub type SclkDivAW<'a, REG> = crate::FieldWriter<'a, REG, 6>;
#[doc = "Field `SCLK_DIV_B` reader - reg_sclk_div_b"]
pub type SclkDivBR = crate::FieldReader;
#[doc = "Field `SCLK_DIV_B` writer - reg_sclk_div_b"]
pub type SclkDivBW<'a, REG> = crate::FieldWriter<'a, REG, 6>;
#[doc = "Field `SCLK_SEL` reader - reg_sclk_sel"]
pub type SclkSelR = crate::BitReader;
#[doc = "Field `SCLK_SEL` writer - reg_sclk_sel"]
pub type SclkSelW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SCLK_ACTIVE` reader - reg_sclk_active"]
pub type SclkActiveR = crate::BitReader;
#[doc = "Field `SCLK_ACTIVE` writer - reg_sclk_active"]
pub type SclkActiveW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:7 - reg_sclk_div_num"]
    #[inline(always)]
    pub fn sclk_div_num(&self) -> SclkDivNumR {
        SclkDivNumR::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:13 - reg_sclk_div_a"]
    #[inline(always)]
    pub fn sclk_div_a(&self) -> SclkDivAR {
        SclkDivAR::new(((self.bits >> 8) & 0x3f) as u8)
    }
    #[doc = "Bits 14:19 - reg_sclk_div_b"]
    #[inline(always)]
    pub fn sclk_div_b(&self) -> SclkDivBR {
        SclkDivBR::new(((self.bits >> 14) & 0x3f) as u8)
    }
    #[doc = "Bit 20 - reg_sclk_sel"]
    #[inline(always)]
    pub fn sclk_sel(&self) -> SclkSelR {
        SclkSelR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - reg_sclk_active"]
    #[inline(always)]
    pub fn sclk_active(&self) -> SclkActiveR {
        SclkActiveR::new(((self.bits >> 21) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:7 - reg_sclk_div_num"]
    #[inline(always)]
    pub fn sclk_div_num(&mut self) -> SclkDivNumW<'_, ClkConfSpec> {
        SclkDivNumW::new(self, 0)
    }
    #[doc = "Bits 8:13 - reg_sclk_div_a"]
    #[inline(always)]
    pub fn sclk_div_a(&mut self) -> SclkDivAW<'_, ClkConfSpec> {
        SclkDivAW::new(self, 8)
    }
    #[doc = "Bits 14:19 - reg_sclk_div_b"]
    #[inline(always)]
    pub fn sclk_div_b(&mut self) -> SclkDivBW<'_, ClkConfSpec> {
        SclkDivBW::new(self, 14)
    }
    #[doc = "Bit 20 - reg_sclk_sel"]
    #[inline(always)]
    pub fn sclk_sel(&mut self) -> SclkSelW<'_, ClkConfSpec> {
        SclkSelW::new(self, 20)
    }
    #[doc = "Bit 21 - reg_sclk_active"]
    #[inline(always)]
    pub fn sclk_active(&mut self) -> SclkActiveW<'_, ClkConfSpec> {
        SclkActiveW::new(self, 21)
    }
}
#[doc = "I2C_CLK_CONF_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`clk_conf::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`clk_conf::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ClkConfSpec;
impl crate::RegisterSpec for ClkConfSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`clk_conf::R`](R) reader structure"]
impl crate::Readable for ClkConfSpec {}
#[doc = "`write(|w| ..)` method takes [`clk_conf::W`](W) writer structure"]
impl crate::Writable for ClkConfSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CLK_CONF to value 0x0020_0000"]
impl crate::Resettable for ClkConfSpec {
    const RESET_VALUE: u32 = 0x0020_0000;
}
