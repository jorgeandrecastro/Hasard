#[doc = "Register `gpio_cfg8` reader"]
pub type R = crate::R<GpioCfg8Spec>;
#[doc = "Register `gpio_cfg8` writer"]
pub type W = crate::W<GpioCfg8Spec>;
#[doc = "Field `reg_gpio_8_ie` reader - "]
pub type RegGpio8IeR = crate::BitReader;
#[doc = "Field `reg_gpio_8_ie` writer - "]
pub type RegGpio8IeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_8_smt` reader - "]
pub type RegGpio8SmtR = crate::BitReader;
#[doc = "Field `reg_gpio_8_smt` writer - "]
pub type RegGpio8SmtW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_8_drv` reader - "]
pub type RegGpio8DrvR = crate::FieldReader;
#[doc = "Field `reg_gpio_8_drv` writer - "]
pub type RegGpio8DrvW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `reg_gpio_8_pu` reader - "]
pub type RegGpio8PuR = crate::BitReader;
#[doc = "Field `reg_gpio_8_pu` writer - "]
pub type RegGpio8PuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_8_pd` reader - "]
pub type RegGpio8PdR = crate::BitReader;
#[doc = "Field `reg_gpio_8_pd` writer - "]
pub type RegGpio8PdW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_8_oe` reader - "]
pub type RegGpio8OeR = crate::BitReader;
#[doc = "Field `reg_gpio_8_oe` writer - "]
pub type RegGpio8OeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_8_func_sel` reader - "]
pub type RegGpio8FuncSelR = crate::FieldReader;
#[doc = "Field `reg_gpio_8_func_sel` writer - "]
pub type RegGpio8FuncSelW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Field `reg_gpio_8_int_mode_set` reader - "]
pub type RegGpio8IntModeSetR = crate::FieldReader;
#[doc = "Field `reg_gpio_8_int_mode_set` writer - "]
pub type RegGpio8IntModeSetW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `reg_gpio_8_int_clr` reader - "]
pub type RegGpio8IntClrR = crate::BitReader;
#[doc = "Field `reg_gpio_8_int_clr` writer - "]
pub type RegGpio8IntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `gpio_8_int_stat` reader - "]
pub type Gpio8IntStatR = crate::BitReader;
#[doc = "Field `reg_gpio_8_int_mask` reader - "]
pub type RegGpio8IntMaskR = crate::BitReader;
#[doc = "Field `reg_gpio_8_int_mask` writer - "]
pub type RegGpio8IntMaskW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_8_o` reader - "]
pub type RegGpio8OR = crate::BitReader;
#[doc = "Field `reg_gpio_8_o` writer - "]
pub type RegGpio8OW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_8_set` reader - "]
pub type RegGpio8SetR = crate::BitReader;
#[doc = "Field `reg_gpio_8_set` writer - "]
pub type RegGpio8SetW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_8_clr` reader - "]
pub type RegGpio8ClrR = crate::BitReader;
#[doc = "Field `reg_gpio_8_clr` writer - "]
pub type RegGpio8ClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_8_i` reader - "]
pub type RegGpio8IR = crate::BitReader;
#[doc = "Field `reg_gpio_8_mode` reader - "]
pub type RegGpio8ModeR = crate::FieldReader;
#[doc = "Field `reg_gpio_8_mode` writer - "]
pub type RegGpio8ModeW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_8_ie(&self) -> RegGpio8IeR {
        RegGpio8IeR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_8_smt(&self) -> RegGpio8SmtR {
        RegGpio8SmtR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_8_drv(&self) -> RegGpio8DrvR {
        RegGpio8DrvR::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_8_pu(&self) -> RegGpio8PuR {
        RegGpio8PuR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_8_pd(&self) -> RegGpio8PdR {
        RegGpio8PdR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn reg_gpio_8_oe(&self) -> RegGpio8OeR {
        RegGpio8OeR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn reg_gpio_8_func_sel(&self) -> RegGpio8FuncSelR {
        RegGpio8FuncSelR::new(((self.bits >> 8) & 0x1f) as u8)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn reg_gpio_8_int_mode_set(&self) -> RegGpio8IntModeSetR {
        RegGpio8IntModeSetR::new(((self.bits >> 16) & 0x0f) as u8)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn reg_gpio_8_int_clr(&self) -> RegGpio8IntClrR {
        RegGpio8IntClrR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn gpio_8_int_stat(&self) -> Gpio8IntStatR {
        Gpio8IntStatR::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn reg_gpio_8_int_mask(&self) -> RegGpio8IntMaskR {
        RegGpio8IntMaskR::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn reg_gpio_8_o(&self) -> RegGpio8OR {
        RegGpio8OR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn reg_gpio_8_set(&self) -> RegGpio8SetR {
        RegGpio8SetR::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn reg_gpio_8_clr(&self) -> RegGpio8ClrR {
        RegGpio8ClrR::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn reg_gpio_8_i(&self) -> RegGpio8IR {
        RegGpio8IR::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bits 30:31"]
    #[inline(always)]
    pub fn reg_gpio_8_mode(&self) -> RegGpio8ModeR {
        RegGpio8ModeR::new(((self.bits >> 30) & 3) as u8)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_8_ie(&mut self) -> RegGpio8IeW<'_, GpioCfg8Spec> {
        RegGpio8IeW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_8_smt(&mut self) -> RegGpio8SmtW<'_, GpioCfg8Spec> {
        RegGpio8SmtW::new(self, 1)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_8_drv(&mut self) -> RegGpio8DrvW<'_, GpioCfg8Spec> {
        RegGpio8DrvW::new(self, 2)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_8_pu(&mut self) -> RegGpio8PuW<'_, GpioCfg8Spec> {
        RegGpio8PuW::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_8_pd(&mut self) -> RegGpio8PdW<'_, GpioCfg8Spec> {
        RegGpio8PdW::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn reg_gpio_8_oe(&mut self) -> RegGpio8OeW<'_, GpioCfg8Spec> {
        RegGpio8OeW::new(self, 6)
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn reg_gpio_8_func_sel(&mut self) -> RegGpio8FuncSelW<'_, GpioCfg8Spec> {
        RegGpio8FuncSelW::new(self, 8)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn reg_gpio_8_int_mode_set(&mut self) -> RegGpio8IntModeSetW<'_, GpioCfg8Spec> {
        RegGpio8IntModeSetW::new(self, 16)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn reg_gpio_8_int_clr(&mut self) -> RegGpio8IntClrW<'_, GpioCfg8Spec> {
        RegGpio8IntClrW::new(self, 20)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn reg_gpio_8_int_mask(&mut self) -> RegGpio8IntMaskW<'_, GpioCfg8Spec> {
        RegGpio8IntMaskW::new(self, 22)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn reg_gpio_8_o(&mut self) -> RegGpio8OW<'_, GpioCfg8Spec> {
        RegGpio8OW::new(self, 24)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn reg_gpio_8_set(&mut self) -> RegGpio8SetW<'_, GpioCfg8Spec> {
        RegGpio8SetW::new(self, 25)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn reg_gpio_8_clr(&mut self) -> RegGpio8ClrW<'_, GpioCfg8Spec> {
        RegGpio8ClrW::new(self, 26)
    }
    #[doc = "Bits 30:31"]
    #[inline(always)]
    pub fn reg_gpio_8_mode(&mut self) -> RegGpio8ModeW<'_, GpioCfg8Spec> {
        RegGpio8ModeW::new(self, 30)
    }
}
#[doc = "gpio_cfg8 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg8::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg8::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpioCfg8Spec;
impl crate::RegisterSpec for GpioCfg8Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpio_cfg8::R`](R) reader structure"]
impl crate::Readable for GpioCfg8Spec {}
#[doc = "`write(|w| ..)` method takes [`gpio_cfg8::W`](W) writer structure"]
impl crate::Writable for GpioCfg8Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpio_cfg8 to value 0x0040_0b02"]
impl crate::Resettable for GpioCfg8Spec {
    const RESET_VALUE: u32 = 0x0040_0b02;
}
