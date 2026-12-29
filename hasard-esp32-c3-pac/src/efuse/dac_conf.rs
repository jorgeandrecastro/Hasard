#[doc = "Register `DAC_CONF` reader"]
pub type R = crate::R<DacConfSpec>;
#[doc = "Register `DAC_CONF` writer"]
pub type W = crate::W<DacConfSpec>;
#[doc = "Field `DAC_CLK_DIV` reader - Controls the division factor of the rising clock of the programming voltage."]
pub type DacClkDivR = crate::FieldReader;
#[doc = "Field `DAC_CLK_DIV` writer - Controls the division factor of the rising clock of the programming voltage."]
pub type DacClkDivW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `DAC_CLK_PAD_SEL` reader - Don't care."]
pub type DacClkPadSelR = crate::BitReader;
#[doc = "Field `DAC_CLK_PAD_SEL` writer - Don't care."]
pub type DacClkPadSelW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `DAC_NUM` reader - Controls the rising period of the programming voltage."]
pub type DacNumR = crate::FieldReader;
#[doc = "Field `DAC_NUM` writer - Controls the rising period of the programming voltage."]
pub type DacNumW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `OE_CLR` reader - Reduces the power supply of the programming voltage."]
pub type OeClrR = crate::BitReader;
#[doc = "Field `OE_CLR` writer - Reduces the power supply of the programming voltage."]
pub type OeClrW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:7 - Controls the division factor of the rising clock of the programming voltage."]
    #[inline(always)]
    pub fn dac_clk_div(&self) -> DacClkDivR {
        DacClkDivR::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bit 8 - Don't care."]
    #[inline(always)]
    pub fn dac_clk_pad_sel(&self) -> DacClkPadSelR {
        DacClkPadSelR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bits 9:16 - Controls the rising period of the programming voltage."]
    #[inline(always)]
    pub fn dac_num(&self) -> DacNumR {
        DacNumR::new(((self.bits >> 9) & 0xff) as u8)
    }
    #[doc = "Bit 17 - Reduces the power supply of the programming voltage."]
    #[inline(always)]
    pub fn oe_clr(&self) -> OeClrR {
        OeClrR::new(((self.bits >> 17) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:7 - Controls the division factor of the rising clock of the programming voltage."]
    #[inline(always)]
    pub fn dac_clk_div(&mut self) -> DacClkDivW<'_, DacConfSpec> {
        DacClkDivW::new(self, 0)
    }
    #[doc = "Bit 8 - Don't care."]
    #[inline(always)]
    pub fn dac_clk_pad_sel(&mut self) -> DacClkPadSelW<'_, DacConfSpec> {
        DacClkPadSelW::new(self, 8)
    }
    #[doc = "Bits 9:16 - Controls the rising period of the programming voltage."]
    #[inline(always)]
    pub fn dac_num(&mut self) -> DacNumW<'_, DacConfSpec> {
        DacNumW::new(self, 9)
    }
    #[doc = "Bit 17 - Reduces the power supply of the programming voltage."]
    #[inline(always)]
    pub fn oe_clr(&mut self) -> OeClrW<'_, DacConfSpec> {
        OeClrW::new(self, 17)
    }
}
#[doc = "Controls the eFuse programming voltage.\n\nYou can [`read`](crate::Reg::read) this register and get [`dac_conf::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dac_conf::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DacConfSpec;
impl crate::RegisterSpec for DacConfSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dac_conf::R`](R) reader structure"]
impl crate::Readable for DacConfSpec {}
#[doc = "`write(|w| ..)` method takes [`dac_conf::W`](W) writer structure"]
impl crate::Writable for DacConfSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DAC_CONF to value 0x0001_fe1c"]
impl crate::Resettable for DacConfSpec {
    const RESET_VALUE: u32 = 0x0001_fe1c;
}
