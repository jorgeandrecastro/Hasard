#[doc = "Register `gpio_cfg7` reader"]
pub type R = crate::R<GpioCfg7Spec>;
#[doc = "Register `gpio_cfg7` writer"]
pub type W = crate::W<GpioCfg7Spec>;
#[doc = "Field `reg_gpio_7_ie` reader - "]
pub type RegGpio7IeR = crate::BitReader;
#[doc = "Field `reg_gpio_7_ie` writer - "]
pub type RegGpio7IeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_7_smt` reader - "]
pub type RegGpio7SmtR = crate::BitReader;
#[doc = "Field `reg_gpio_7_smt` writer - "]
pub type RegGpio7SmtW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_7_drv` reader - "]
pub type RegGpio7DrvR = crate::FieldReader;
#[doc = "Field `reg_gpio_7_drv` writer - "]
pub type RegGpio7DrvW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `reg_gpio_7_pu` reader - "]
pub type RegGpio7PuR = crate::BitReader;
#[doc = "Field `reg_gpio_7_pu` writer - "]
pub type RegGpio7PuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_7_pd` reader - "]
pub type RegGpio7PdR = crate::BitReader;
#[doc = "Field `reg_gpio_7_pd` writer - "]
pub type RegGpio7PdW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_7_oe` reader - "]
pub type RegGpio7OeR = crate::BitReader;
#[doc = "Field `reg_gpio_7_oe` writer - "]
pub type RegGpio7OeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_7_func_sel` reader - "]
pub type RegGpio7FuncSelR = crate::FieldReader;
#[doc = "Field `reg_gpio_7_func_sel` writer - "]
pub type RegGpio7FuncSelW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Field `reg_gpio_7_int_mode_set` reader - "]
pub type RegGpio7IntModeSetR = crate::FieldReader;
#[doc = "Field `reg_gpio_7_int_mode_set` writer - "]
pub type RegGpio7IntModeSetW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `reg_gpio_7_int_clr` reader - "]
pub type RegGpio7IntClrR = crate::BitReader;
#[doc = "Field `reg_gpio_7_int_clr` writer - "]
pub type RegGpio7IntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `gpio_7_int_stat` reader - "]
pub type Gpio7IntStatR = crate::BitReader;
#[doc = "Field `reg_gpio_7_int_mask` reader - "]
pub type RegGpio7IntMaskR = crate::BitReader;
#[doc = "Field `reg_gpio_7_int_mask` writer - "]
pub type RegGpio7IntMaskW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_7_o` reader - "]
pub type RegGpio7OR = crate::BitReader;
#[doc = "Field `reg_gpio_7_o` writer - "]
pub type RegGpio7OW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_7_set` reader - "]
pub type RegGpio7SetR = crate::BitReader;
#[doc = "Field `reg_gpio_7_set` writer - "]
pub type RegGpio7SetW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_7_clr` reader - "]
pub type RegGpio7ClrR = crate::BitReader;
#[doc = "Field `reg_gpio_7_clr` writer - "]
pub type RegGpio7ClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_7_i` reader - "]
pub type RegGpio7IR = crate::BitReader;
#[doc = "Field `reg_gpio_7_mode` reader - "]
pub type RegGpio7ModeR = crate::FieldReader;
#[doc = "Field `reg_gpio_7_mode` writer - "]
pub type RegGpio7ModeW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_7_ie(&self) -> RegGpio7IeR {
        RegGpio7IeR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_7_smt(&self) -> RegGpio7SmtR {
        RegGpio7SmtR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_7_drv(&self) -> RegGpio7DrvR {
        RegGpio7DrvR::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_7_pu(&self) -> RegGpio7PuR {
        RegGpio7PuR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_7_pd(&self) -> RegGpio7PdR {
        RegGpio7PdR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn reg_gpio_7_oe(&self) -> RegGpio7OeR {
        RegGpio7OeR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn reg_gpio_7_func_sel(&self) -> RegGpio7FuncSelR {
        RegGpio7FuncSelR::new(((self.bits >> 8) & 0x1f) as u8)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn reg_gpio_7_int_mode_set(&self) -> RegGpio7IntModeSetR {
        RegGpio7IntModeSetR::new(((self.bits >> 16) & 0x0f) as u8)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn reg_gpio_7_int_clr(&self) -> RegGpio7IntClrR {
        RegGpio7IntClrR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn gpio_7_int_stat(&self) -> Gpio7IntStatR {
        Gpio7IntStatR::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn reg_gpio_7_int_mask(&self) -> RegGpio7IntMaskR {
        RegGpio7IntMaskR::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn reg_gpio_7_o(&self) -> RegGpio7OR {
        RegGpio7OR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn reg_gpio_7_set(&self) -> RegGpio7SetR {
        RegGpio7SetR::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn reg_gpio_7_clr(&self) -> RegGpio7ClrR {
        RegGpio7ClrR::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn reg_gpio_7_i(&self) -> RegGpio7IR {
        RegGpio7IR::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bits 30:31"]
    #[inline(always)]
    pub fn reg_gpio_7_mode(&self) -> RegGpio7ModeR {
        RegGpio7ModeR::new(((self.bits >> 30) & 3) as u8)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_7_ie(&mut self) -> RegGpio7IeW<'_, GpioCfg7Spec> {
        RegGpio7IeW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_7_smt(&mut self) -> RegGpio7SmtW<'_, GpioCfg7Spec> {
        RegGpio7SmtW::new(self, 1)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_7_drv(&mut self) -> RegGpio7DrvW<'_, GpioCfg7Spec> {
        RegGpio7DrvW::new(self, 2)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_7_pu(&mut self) -> RegGpio7PuW<'_, GpioCfg7Spec> {
        RegGpio7PuW::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_7_pd(&mut self) -> RegGpio7PdW<'_, GpioCfg7Spec> {
        RegGpio7PdW::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn reg_gpio_7_oe(&mut self) -> RegGpio7OeW<'_, GpioCfg7Spec> {
        RegGpio7OeW::new(self, 6)
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn reg_gpio_7_func_sel(&mut self) -> RegGpio7FuncSelW<'_, GpioCfg7Spec> {
        RegGpio7FuncSelW::new(self, 8)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn reg_gpio_7_int_mode_set(&mut self) -> RegGpio7IntModeSetW<'_, GpioCfg7Spec> {
        RegGpio7IntModeSetW::new(self, 16)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn reg_gpio_7_int_clr(&mut self) -> RegGpio7IntClrW<'_, GpioCfg7Spec> {
        RegGpio7IntClrW::new(self, 20)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn reg_gpio_7_int_mask(&mut self) -> RegGpio7IntMaskW<'_, GpioCfg7Spec> {
        RegGpio7IntMaskW::new(self, 22)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn reg_gpio_7_o(&mut self) -> RegGpio7OW<'_, GpioCfg7Spec> {
        RegGpio7OW::new(self, 24)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn reg_gpio_7_set(&mut self) -> RegGpio7SetW<'_, GpioCfg7Spec> {
        RegGpio7SetW::new(self, 25)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn reg_gpio_7_clr(&mut self) -> RegGpio7ClrW<'_, GpioCfg7Spec> {
        RegGpio7ClrW::new(self, 26)
    }
    #[doc = "Bits 30:31"]
    #[inline(always)]
    pub fn reg_gpio_7_mode(&mut self) -> RegGpio7ModeW<'_, GpioCfg7Spec> {
        RegGpio7ModeW::new(self, 30)
    }
}
#[doc = "gpio_cfg7 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg7::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg7::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpioCfg7Spec;
impl crate::RegisterSpec for GpioCfg7Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpio_cfg7::R`](R) reader structure"]
impl crate::Readable for GpioCfg7Spec {}
#[doc = "`write(|w| ..)` method takes [`gpio_cfg7::W`](W) writer structure"]
impl crate::Writable for GpioCfg7Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpio_cfg7 to value 0x0040_0b02"]
impl crate::Resettable for GpioCfg7Spec {
    const RESET_VALUE: u32 = 0x0040_0b02;
}
