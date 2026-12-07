#[doc = "Register `gpio_cfg6` reader"]
pub type R = crate::R<GpioCfg6Spec>;
#[doc = "Register `gpio_cfg6` writer"]
pub type W = crate::W<GpioCfg6Spec>;
#[doc = "Field `reg_gpio_6_ie` reader - "]
pub type RegGpio6IeR = crate::BitReader;
#[doc = "Field `reg_gpio_6_ie` writer - "]
pub type RegGpio6IeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_6_smt` reader - "]
pub type RegGpio6SmtR = crate::BitReader;
#[doc = "Field `reg_gpio_6_smt` writer - "]
pub type RegGpio6SmtW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_6_drv` reader - "]
pub type RegGpio6DrvR = crate::FieldReader;
#[doc = "Field `reg_gpio_6_drv` writer - "]
pub type RegGpio6DrvW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `reg_gpio_6_pu` reader - "]
pub type RegGpio6PuR = crate::BitReader;
#[doc = "Field `reg_gpio_6_pu` writer - "]
pub type RegGpio6PuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_6_pd` reader - "]
pub type RegGpio6PdR = crate::BitReader;
#[doc = "Field `reg_gpio_6_pd` writer - "]
pub type RegGpio6PdW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_6_oe` reader - "]
pub type RegGpio6OeR = crate::BitReader;
#[doc = "Field `reg_gpio_6_oe` writer - "]
pub type RegGpio6OeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_6_func_sel` reader - "]
pub type RegGpio6FuncSelR = crate::FieldReader;
#[doc = "Field `reg_gpio_6_func_sel` writer - "]
pub type RegGpio6FuncSelW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Field `reg_gpio_6_int_mode_set` reader - "]
pub type RegGpio6IntModeSetR = crate::FieldReader;
#[doc = "Field `reg_gpio_6_int_mode_set` writer - "]
pub type RegGpio6IntModeSetW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `reg_gpio_6_int_clr` reader - "]
pub type RegGpio6IntClrR = crate::BitReader;
#[doc = "Field `reg_gpio_6_int_clr` writer - "]
pub type RegGpio6IntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `gpio_6_int_stat` reader - "]
pub type Gpio6IntStatR = crate::BitReader;
#[doc = "Field `reg_gpio_6_int_mask` reader - "]
pub type RegGpio6IntMaskR = crate::BitReader;
#[doc = "Field `reg_gpio_6_int_mask` writer - "]
pub type RegGpio6IntMaskW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_6_o` reader - "]
pub type RegGpio6OR = crate::BitReader;
#[doc = "Field `reg_gpio_6_o` writer - "]
pub type RegGpio6OW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_6_set` reader - "]
pub type RegGpio6SetR = crate::BitReader;
#[doc = "Field `reg_gpio_6_set` writer - "]
pub type RegGpio6SetW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_6_clr` reader - "]
pub type RegGpio6ClrR = crate::BitReader;
#[doc = "Field `reg_gpio_6_clr` writer - "]
pub type RegGpio6ClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_6_i` reader - "]
pub type RegGpio6IR = crate::BitReader;
#[doc = "Field `reg_gpio_6_mode` reader - "]
pub type RegGpio6ModeR = crate::FieldReader;
#[doc = "Field `reg_gpio_6_mode` writer - "]
pub type RegGpio6ModeW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_6_ie(&self) -> RegGpio6IeR {
        RegGpio6IeR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_6_smt(&self) -> RegGpio6SmtR {
        RegGpio6SmtR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_6_drv(&self) -> RegGpio6DrvR {
        RegGpio6DrvR::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_6_pu(&self) -> RegGpio6PuR {
        RegGpio6PuR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_6_pd(&self) -> RegGpio6PdR {
        RegGpio6PdR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn reg_gpio_6_oe(&self) -> RegGpio6OeR {
        RegGpio6OeR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn reg_gpio_6_func_sel(&self) -> RegGpio6FuncSelR {
        RegGpio6FuncSelR::new(((self.bits >> 8) & 0x1f) as u8)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn reg_gpio_6_int_mode_set(&self) -> RegGpio6IntModeSetR {
        RegGpio6IntModeSetR::new(((self.bits >> 16) & 0x0f) as u8)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn reg_gpio_6_int_clr(&self) -> RegGpio6IntClrR {
        RegGpio6IntClrR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn gpio_6_int_stat(&self) -> Gpio6IntStatR {
        Gpio6IntStatR::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn reg_gpio_6_int_mask(&self) -> RegGpio6IntMaskR {
        RegGpio6IntMaskR::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn reg_gpio_6_o(&self) -> RegGpio6OR {
        RegGpio6OR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn reg_gpio_6_set(&self) -> RegGpio6SetR {
        RegGpio6SetR::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn reg_gpio_6_clr(&self) -> RegGpio6ClrR {
        RegGpio6ClrR::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn reg_gpio_6_i(&self) -> RegGpio6IR {
        RegGpio6IR::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bits 30:31"]
    #[inline(always)]
    pub fn reg_gpio_6_mode(&self) -> RegGpio6ModeR {
        RegGpio6ModeR::new(((self.bits >> 30) & 3) as u8)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_6_ie(&mut self) -> RegGpio6IeW<'_, GpioCfg6Spec> {
        RegGpio6IeW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_6_smt(&mut self) -> RegGpio6SmtW<'_, GpioCfg6Spec> {
        RegGpio6SmtW::new(self, 1)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_6_drv(&mut self) -> RegGpio6DrvW<'_, GpioCfg6Spec> {
        RegGpio6DrvW::new(self, 2)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_6_pu(&mut self) -> RegGpio6PuW<'_, GpioCfg6Spec> {
        RegGpio6PuW::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_6_pd(&mut self) -> RegGpio6PdW<'_, GpioCfg6Spec> {
        RegGpio6PdW::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn reg_gpio_6_oe(&mut self) -> RegGpio6OeW<'_, GpioCfg6Spec> {
        RegGpio6OeW::new(self, 6)
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn reg_gpio_6_func_sel(&mut self) -> RegGpio6FuncSelW<'_, GpioCfg6Spec> {
        RegGpio6FuncSelW::new(self, 8)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn reg_gpio_6_int_mode_set(&mut self) -> RegGpio6IntModeSetW<'_, GpioCfg6Spec> {
        RegGpio6IntModeSetW::new(self, 16)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn reg_gpio_6_int_clr(&mut self) -> RegGpio6IntClrW<'_, GpioCfg6Spec> {
        RegGpio6IntClrW::new(self, 20)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn reg_gpio_6_int_mask(&mut self) -> RegGpio6IntMaskW<'_, GpioCfg6Spec> {
        RegGpio6IntMaskW::new(self, 22)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn reg_gpio_6_o(&mut self) -> RegGpio6OW<'_, GpioCfg6Spec> {
        RegGpio6OW::new(self, 24)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn reg_gpio_6_set(&mut self) -> RegGpio6SetW<'_, GpioCfg6Spec> {
        RegGpio6SetW::new(self, 25)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn reg_gpio_6_clr(&mut self) -> RegGpio6ClrW<'_, GpioCfg6Spec> {
        RegGpio6ClrW::new(self, 26)
    }
    #[doc = "Bits 30:31"]
    #[inline(always)]
    pub fn reg_gpio_6_mode(&mut self) -> RegGpio6ModeW<'_, GpioCfg6Spec> {
        RegGpio6ModeW::new(self, 30)
    }
}
#[doc = "gpio_cfg6 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg6::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg6::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpioCfg6Spec;
impl crate::RegisterSpec for GpioCfg6Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpio_cfg6::R`](R) reader structure"]
impl crate::Readable for GpioCfg6Spec {}
#[doc = "`write(|w| ..)` method takes [`gpio_cfg6::W`](W) writer structure"]
impl crate::Writable for GpioCfg6Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpio_cfg6 to value 0x0040_0b02"]
impl crate::Resettable for GpioCfg6Spec {
    const RESET_VALUE: u32 = 0x0040_0b02;
}
