#[doc = "Register `gpio_cfg5` reader"]
pub type R = crate::R<GpioCfg5Spec>;
#[doc = "Register `gpio_cfg5` writer"]
pub type W = crate::W<GpioCfg5Spec>;
#[doc = "Field `reg_gpio_5_ie` reader - "]
pub type RegGpio5IeR = crate::BitReader;
#[doc = "Field `reg_gpio_5_ie` writer - "]
pub type RegGpio5IeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_5_smt` reader - "]
pub type RegGpio5SmtR = crate::BitReader;
#[doc = "Field `reg_gpio_5_smt` writer - "]
pub type RegGpio5SmtW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_5_drv` reader - "]
pub type RegGpio5DrvR = crate::FieldReader;
#[doc = "Field `reg_gpio_5_drv` writer - "]
pub type RegGpio5DrvW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `reg_gpio_5_pu` reader - "]
pub type RegGpio5PuR = crate::BitReader;
#[doc = "Field `reg_gpio_5_pu` writer - "]
pub type RegGpio5PuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_5_pd` reader - "]
pub type RegGpio5PdR = crate::BitReader;
#[doc = "Field `reg_gpio_5_pd` writer - "]
pub type RegGpio5PdW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_5_oe` reader - "]
pub type RegGpio5OeR = crate::BitReader;
#[doc = "Field `reg_gpio_5_oe` writer - "]
pub type RegGpio5OeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_5_func_sel` reader - "]
pub type RegGpio5FuncSelR = crate::FieldReader;
#[doc = "Field `reg_gpio_5_func_sel` writer - "]
pub type RegGpio5FuncSelW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Field `reg_gpio_5_int_mode_set` reader - "]
pub type RegGpio5IntModeSetR = crate::FieldReader;
#[doc = "Field `reg_gpio_5_int_mode_set` writer - "]
pub type RegGpio5IntModeSetW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `reg_gpio_5_int_clr` reader - "]
pub type RegGpio5IntClrR = crate::BitReader;
#[doc = "Field `reg_gpio_5_int_clr` writer - "]
pub type RegGpio5IntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `gpio_5_int_stat` reader - "]
pub type Gpio5IntStatR = crate::BitReader;
#[doc = "Field `reg_gpio_5_int_mask` reader - "]
pub type RegGpio5IntMaskR = crate::BitReader;
#[doc = "Field `reg_gpio_5_int_mask` writer - "]
pub type RegGpio5IntMaskW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_5_o` reader - "]
pub type RegGpio5OR = crate::BitReader;
#[doc = "Field `reg_gpio_5_o` writer - "]
pub type RegGpio5OW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_5_set` reader - "]
pub type RegGpio5SetR = crate::BitReader;
#[doc = "Field `reg_gpio_5_set` writer - "]
pub type RegGpio5SetW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_5_clr` reader - "]
pub type RegGpio5ClrR = crate::BitReader;
#[doc = "Field `reg_gpio_5_clr` writer - "]
pub type RegGpio5ClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_5_i` reader - "]
pub type RegGpio5IR = crate::BitReader;
#[doc = "Field `reg_gpio_5_mode` reader - "]
pub type RegGpio5ModeR = crate::FieldReader;
#[doc = "Field `reg_gpio_5_mode` writer - "]
pub type RegGpio5ModeW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_5_ie(&self) -> RegGpio5IeR {
        RegGpio5IeR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_5_smt(&self) -> RegGpio5SmtR {
        RegGpio5SmtR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_5_drv(&self) -> RegGpio5DrvR {
        RegGpio5DrvR::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_5_pu(&self) -> RegGpio5PuR {
        RegGpio5PuR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_5_pd(&self) -> RegGpio5PdR {
        RegGpio5PdR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn reg_gpio_5_oe(&self) -> RegGpio5OeR {
        RegGpio5OeR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn reg_gpio_5_func_sel(&self) -> RegGpio5FuncSelR {
        RegGpio5FuncSelR::new(((self.bits >> 8) & 0x1f) as u8)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn reg_gpio_5_int_mode_set(&self) -> RegGpio5IntModeSetR {
        RegGpio5IntModeSetR::new(((self.bits >> 16) & 0x0f) as u8)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn reg_gpio_5_int_clr(&self) -> RegGpio5IntClrR {
        RegGpio5IntClrR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn gpio_5_int_stat(&self) -> Gpio5IntStatR {
        Gpio5IntStatR::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn reg_gpio_5_int_mask(&self) -> RegGpio5IntMaskR {
        RegGpio5IntMaskR::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn reg_gpio_5_o(&self) -> RegGpio5OR {
        RegGpio5OR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn reg_gpio_5_set(&self) -> RegGpio5SetR {
        RegGpio5SetR::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn reg_gpio_5_clr(&self) -> RegGpio5ClrR {
        RegGpio5ClrR::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn reg_gpio_5_i(&self) -> RegGpio5IR {
        RegGpio5IR::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bits 30:31"]
    #[inline(always)]
    pub fn reg_gpio_5_mode(&self) -> RegGpio5ModeR {
        RegGpio5ModeR::new(((self.bits >> 30) & 3) as u8)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_5_ie(&mut self) -> RegGpio5IeW<'_, GpioCfg5Spec> {
        RegGpio5IeW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_5_smt(&mut self) -> RegGpio5SmtW<'_, GpioCfg5Spec> {
        RegGpio5SmtW::new(self, 1)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_5_drv(&mut self) -> RegGpio5DrvW<'_, GpioCfg5Spec> {
        RegGpio5DrvW::new(self, 2)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_5_pu(&mut self) -> RegGpio5PuW<'_, GpioCfg5Spec> {
        RegGpio5PuW::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_5_pd(&mut self) -> RegGpio5PdW<'_, GpioCfg5Spec> {
        RegGpio5PdW::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn reg_gpio_5_oe(&mut self) -> RegGpio5OeW<'_, GpioCfg5Spec> {
        RegGpio5OeW::new(self, 6)
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn reg_gpio_5_func_sel(&mut self) -> RegGpio5FuncSelW<'_, GpioCfg5Spec> {
        RegGpio5FuncSelW::new(self, 8)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn reg_gpio_5_int_mode_set(&mut self) -> RegGpio5IntModeSetW<'_, GpioCfg5Spec> {
        RegGpio5IntModeSetW::new(self, 16)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn reg_gpio_5_int_clr(&mut self) -> RegGpio5IntClrW<'_, GpioCfg5Spec> {
        RegGpio5IntClrW::new(self, 20)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn reg_gpio_5_int_mask(&mut self) -> RegGpio5IntMaskW<'_, GpioCfg5Spec> {
        RegGpio5IntMaskW::new(self, 22)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn reg_gpio_5_o(&mut self) -> RegGpio5OW<'_, GpioCfg5Spec> {
        RegGpio5OW::new(self, 24)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn reg_gpio_5_set(&mut self) -> RegGpio5SetW<'_, GpioCfg5Spec> {
        RegGpio5SetW::new(self, 25)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn reg_gpio_5_clr(&mut self) -> RegGpio5ClrW<'_, GpioCfg5Spec> {
        RegGpio5ClrW::new(self, 26)
    }
    #[doc = "Bits 30:31"]
    #[inline(always)]
    pub fn reg_gpio_5_mode(&mut self) -> RegGpio5ModeW<'_, GpioCfg5Spec> {
        RegGpio5ModeW::new(self, 30)
    }
}
#[doc = "gpio_cfg5 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg5::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg5::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpioCfg5Spec;
impl crate::RegisterSpec for GpioCfg5Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpio_cfg5::R`](R) reader structure"]
impl crate::Readable for GpioCfg5Spec {}
#[doc = "`write(|w| ..)` method takes [`gpio_cfg5::W`](W) writer structure"]
impl crate::Writable for GpioCfg5Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpio_cfg5 to value 0x0040_0b02"]
impl crate::Resettable for GpioCfg5Spec {
    const RESET_VALUE: u32 = 0x0040_0b02;
}
