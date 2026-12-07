#[doc = "Register `gpio_cfg2` reader"]
pub type R = crate::R<GpioCfg2Spec>;
#[doc = "Register `gpio_cfg2` writer"]
pub type W = crate::W<GpioCfg2Spec>;
#[doc = "Field `reg_gpio_2_ie` reader - "]
pub type RegGpio2IeR = crate::BitReader;
#[doc = "Field `reg_gpio_2_ie` writer - "]
pub type RegGpio2IeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_2_smt` reader - "]
pub type RegGpio2SmtR = crate::BitReader;
#[doc = "Field `reg_gpio_2_smt` writer - "]
pub type RegGpio2SmtW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_2_drv` reader - "]
pub type RegGpio2DrvR = crate::FieldReader;
#[doc = "Field `reg_gpio_2_drv` writer - "]
pub type RegGpio2DrvW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `reg_gpio_2_pu` reader - "]
pub type RegGpio2PuR = crate::BitReader;
#[doc = "Field `reg_gpio_2_pu` writer - "]
pub type RegGpio2PuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_2_pd` reader - "]
pub type RegGpio2PdR = crate::BitReader;
#[doc = "Field `reg_gpio_2_pd` writer - "]
pub type RegGpio2PdW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_2_oe` reader - "]
pub type RegGpio2OeR = crate::BitReader;
#[doc = "Field `reg_gpio_2_oe` writer - "]
pub type RegGpio2OeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_2_func_sel` reader - "]
pub type RegGpio2FuncSelR = crate::FieldReader;
#[doc = "Field `reg_gpio_2_func_sel` writer - "]
pub type RegGpio2FuncSelW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Field `reg_gpio_2_int_mode_set` reader - "]
pub type RegGpio2IntModeSetR = crate::FieldReader;
#[doc = "Field `reg_gpio_2_int_mode_set` writer - "]
pub type RegGpio2IntModeSetW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `reg_gpio_2_int_clr` reader - "]
pub type RegGpio2IntClrR = crate::BitReader;
#[doc = "Field `reg_gpio_2_int_clr` writer - "]
pub type RegGpio2IntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `gpio_2_int_stat` reader - "]
pub type Gpio2IntStatR = crate::BitReader;
#[doc = "Field `reg_gpio_2_int_mask` reader - "]
pub type RegGpio2IntMaskR = crate::BitReader;
#[doc = "Field `reg_gpio_2_int_mask` writer - "]
pub type RegGpio2IntMaskW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_2_o` reader - "]
pub type RegGpio2OR = crate::BitReader;
#[doc = "Field `reg_gpio_2_o` writer - "]
pub type RegGpio2OW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_2_set` reader - "]
pub type RegGpio2SetR = crate::BitReader;
#[doc = "Field `reg_gpio_2_set` writer - "]
pub type RegGpio2SetW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_2_clr` reader - "]
pub type RegGpio2ClrR = crate::BitReader;
#[doc = "Field `reg_gpio_2_clr` writer - "]
pub type RegGpio2ClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_2_i` reader - "]
pub type RegGpio2IR = crate::BitReader;
#[doc = "Field `reg_gpio_2_mode` reader - "]
pub type RegGpio2ModeR = crate::FieldReader;
#[doc = "Field `reg_gpio_2_mode` writer - "]
pub type RegGpio2ModeW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_2_ie(&self) -> RegGpio2IeR {
        RegGpio2IeR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_2_smt(&self) -> RegGpio2SmtR {
        RegGpio2SmtR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_2_drv(&self) -> RegGpio2DrvR {
        RegGpio2DrvR::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_2_pu(&self) -> RegGpio2PuR {
        RegGpio2PuR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_2_pd(&self) -> RegGpio2PdR {
        RegGpio2PdR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn reg_gpio_2_oe(&self) -> RegGpio2OeR {
        RegGpio2OeR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn reg_gpio_2_func_sel(&self) -> RegGpio2FuncSelR {
        RegGpio2FuncSelR::new(((self.bits >> 8) & 0x1f) as u8)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn reg_gpio_2_int_mode_set(&self) -> RegGpio2IntModeSetR {
        RegGpio2IntModeSetR::new(((self.bits >> 16) & 0x0f) as u8)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn reg_gpio_2_int_clr(&self) -> RegGpio2IntClrR {
        RegGpio2IntClrR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn gpio_2_int_stat(&self) -> Gpio2IntStatR {
        Gpio2IntStatR::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn reg_gpio_2_int_mask(&self) -> RegGpio2IntMaskR {
        RegGpio2IntMaskR::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn reg_gpio_2_o(&self) -> RegGpio2OR {
        RegGpio2OR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn reg_gpio_2_set(&self) -> RegGpio2SetR {
        RegGpio2SetR::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn reg_gpio_2_clr(&self) -> RegGpio2ClrR {
        RegGpio2ClrR::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn reg_gpio_2_i(&self) -> RegGpio2IR {
        RegGpio2IR::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bits 30:31"]
    #[inline(always)]
    pub fn reg_gpio_2_mode(&self) -> RegGpio2ModeR {
        RegGpio2ModeR::new(((self.bits >> 30) & 3) as u8)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_2_ie(&mut self) -> RegGpio2IeW<'_, GpioCfg2Spec> {
        RegGpio2IeW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_2_smt(&mut self) -> RegGpio2SmtW<'_, GpioCfg2Spec> {
        RegGpio2SmtW::new(self, 1)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_2_drv(&mut self) -> RegGpio2DrvW<'_, GpioCfg2Spec> {
        RegGpio2DrvW::new(self, 2)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_2_pu(&mut self) -> RegGpio2PuW<'_, GpioCfg2Spec> {
        RegGpio2PuW::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_2_pd(&mut self) -> RegGpio2PdW<'_, GpioCfg2Spec> {
        RegGpio2PdW::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn reg_gpio_2_oe(&mut self) -> RegGpio2OeW<'_, GpioCfg2Spec> {
        RegGpio2OeW::new(self, 6)
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn reg_gpio_2_func_sel(&mut self) -> RegGpio2FuncSelW<'_, GpioCfg2Spec> {
        RegGpio2FuncSelW::new(self, 8)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn reg_gpio_2_int_mode_set(&mut self) -> RegGpio2IntModeSetW<'_, GpioCfg2Spec> {
        RegGpio2IntModeSetW::new(self, 16)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn reg_gpio_2_int_clr(&mut self) -> RegGpio2IntClrW<'_, GpioCfg2Spec> {
        RegGpio2IntClrW::new(self, 20)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn reg_gpio_2_int_mask(&mut self) -> RegGpio2IntMaskW<'_, GpioCfg2Spec> {
        RegGpio2IntMaskW::new(self, 22)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn reg_gpio_2_o(&mut self) -> RegGpio2OW<'_, GpioCfg2Spec> {
        RegGpio2OW::new(self, 24)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn reg_gpio_2_set(&mut self) -> RegGpio2SetW<'_, GpioCfg2Spec> {
        RegGpio2SetW::new(self, 25)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn reg_gpio_2_clr(&mut self) -> RegGpio2ClrW<'_, GpioCfg2Spec> {
        RegGpio2ClrW::new(self, 26)
    }
    #[doc = "Bits 30:31"]
    #[inline(always)]
    pub fn reg_gpio_2_mode(&mut self) -> RegGpio2ModeW<'_, GpioCfg2Spec> {
        RegGpio2ModeW::new(self, 30)
    }
}
#[doc = "gpio_cfg2 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg2::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg2::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpioCfg2Spec;
impl crate::RegisterSpec for GpioCfg2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpio_cfg2::R`](R) reader structure"]
impl crate::Readable for GpioCfg2Spec {}
#[doc = "`write(|w| ..)` method takes [`gpio_cfg2::W`](W) writer structure"]
impl crate::Writable for GpioCfg2Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpio_cfg2 to value 0x0040_0b02"]
impl crate::Resettable for GpioCfg2Spec {
    const RESET_VALUE: u32 = 0x0040_0b02;
}
