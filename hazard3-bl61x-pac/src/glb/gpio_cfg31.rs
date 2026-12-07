#[doc = "Register `gpio_cfg31` reader"]
pub type R = crate::R<GpioCfg31Spec>;
#[doc = "Register `gpio_cfg31` writer"]
pub type W = crate::W<GpioCfg31Spec>;
#[doc = "Field `reg_gpio_31_ie` reader - "]
pub type RegGpio31IeR = crate::BitReader;
#[doc = "Field `reg_gpio_31_ie` writer - "]
pub type RegGpio31IeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_31_smt` reader - "]
pub type RegGpio31SmtR = crate::BitReader;
#[doc = "Field `reg_gpio_31_smt` writer - "]
pub type RegGpio31SmtW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_31_drv` reader - "]
pub type RegGpio31DrvR = crate::FieldReader;
#[doc = "Field `reg_gpio_31_drv` writer - "]
pub type RegGpio31DrvW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `reg_gpio_31_pu` reader - "]
pub type RegGpio31PuR = crate::BitReader;
#[doc = "Field `reg_gpio_31_pu` writer - "]
pub type RegGpio31PuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_31_pd` reader - "]
pub type RegGpio31PdR = crate::BitReader;
#[doc = "Field `reg_gpio_31_pd` writer - "]
pub type RegGpio31PdW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_31_oe` reader - "]
pub type RegGpio31OeR = crate::BitReader;
#[doc = "Field `reg_gpio_31_oe` writer - "]
pub type RegGpio31OeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_31_func_sel` reader - "]
pub type RegGpio31FuncSelR = crate::FieldReader;
#[doc = "Field `reg_gpio_31_func_sel` writer - "]
pub type RegGpio31FuncSelW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Field `reg_gpio_31_int_mode_set` reader - "]
pub type RegGpio31IntModeSetR = crate::FieldReader;
#[doc = "Field `reg_gpio_31_int_mode_set` writer - "]
pub type RegGpio31IntModeSetW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `reg_gpio_31_int_clr` reader - "]
pub type RegGpio31IntClrR = crate::BitReader;
#[doc = "Field `reg_gpio_31_int_clr` writer - "]
pub type RegGpio31IntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `gpio_31_int_stat` reader - "]
pub type Gpio31IntStatR = crate::BitReader;
#[doc = "Field `reg_gpio_31_int_mask` reader - "]
pub type RegGpio31IntMaskR = crate::BitReader;
#[doc = "Field `reg_gpio_31_int_mask` writer - "]
pub type RegGpio31IntMaskW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_31_o` reader - "]
pub type RegGpio31OR = crate::BitReader;
#[doc = "Field `reg_gpio_31_o` writer - "]
pub type RegGpio31OW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_31_set` reader - "]
pub type RegGpio31SetR = crate::BitReader;
#[doc = "Field `reg_gpio_31_set` writer - "]
pub type RegGpio31SetW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_31_clr` reader - "]
pub type RegGpio31ClrR = crate::BitReader;
#[doc = "Field `reg_gpio_31_clr` writer - "]
pub type RegGpio31ClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_31_i` reader - "]
pub type RegGpio31IR = crate::BitReader;
#[doc = "Field `reg_gpio_31_mode` reader - "]
pub type RegGpio31ModeR = crate::FieldReader;
#[doc = "Field `reg_gpio_31_mode` writer - "]
pub type RegGpio31ModeW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_31_ie(&self) -> RegGpio31IeR {
        RegGpio31IeR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_31_smt(&self) -> RegGpio31SmtR {
        RegGpio31SmtR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_31_drv(&self) -> RegGpio31DrvR {
        RegGpio31DrvR::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_31_pu(&self) -> RegGpio31PuR {
        RegGpio31PuR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_31_pd(&self) -> RegGpio31PdR {
        RegGpio31PdR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn reg_gpio_31_oe(&self) -> RegGpio31OeR {
        RegGpio31OeR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn reg_gpio_31_func_sel(&self) -> RegGpio31FuncSelR {
        RegGpio31FuncSelR::new(((self.bits >> 8) & 0x1f) as u8)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn reg_gpio_31_int_mode_set(&self) -> RegGpio31IntModeSetR {
        RegGpio31IntModeSetR::new(((self.bits >> 16) & 0x0f) as u8)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn reg_gpio_31_int_clr(&self) -> RegGpio31IntClrR {
        RegGpio31IntClrR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn gpio_31_int_stat(&self) -> Gpio31IntStatR {
        Gpio31IntStatR::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn reg_gpio_31_int_mask(&self) -> RegGpio31IntMaskR {
        RegGpio31IntMaskR::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn reg_gpio_31_o(&self) -> RegGpio31OR {
        RegGpio31OR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn reg_gpio_31_set(&self) -> RegGpio31SetR {
        RegGpio31SetR::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn reg_gpio_31_clr(&self) -> RegGpio31ClrR {
        RegGpio31ClrR::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn reg_gpio_31_i(&self) -> RegGpio31IR {
        RegGpio31IR::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bits 30:31"]
    #[inline(always)]
    pub fn reg_gpio_31_mode(&self) -> RegGpio31ModeR {
        RegGpio31ModeR::new(((self.bits >> 30) & 3) as u8)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_31_ie(&mut self) -> RegGpio31IeW<'_, GpioCfg31Spec> {
        RegGpio31IeW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_31_smt(&mut self) -> RegGpio31SmtW<'_, GpioCfg31Spec> {
        RegGpio31SmtW::new(self, 1)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_31_drv(&mut self) -> RegGpio31DrvW<'_, GpioCfg31Spec> {
        RegGpio31DrvW::new(self, 2)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_31_pu(&mut self) -> RegGpio31PuW<'_, GpioCfg31Spec> {
        RegGpio31PuW::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_31_pd(&mut self) -> RegGpio31PdW<'_, GpioCfg31Spec> {
        RegGpio31PdW::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn reg_gpio_31_oe(&mut self) -> RegGpio31OeW<'_, GpioCfg31Spec> {
        RegGpio31OeW::new(self, 6)
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn reg_gpio_31_func_sel(&mut self) -> RegGpio31FuncSelW<'_, GpioCfg31Spec> {
        RegGpio31FuncSelW::new(self, 8)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn reg_gpio_31_int_mode_set(&mut self) -> RegGpio31IntModeSetW<'_, GpioCfg31Spec> {
        RegGpio31IntModeSetW::new(self, 16)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn reg_gpio_31_int_clr(&mut self) -> RegGpio31IntClrW<'_, GpioCfg31Spec> {
        RegGpio31IntClrW::new(self, 20)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn reg_gpio_31_int_mask(&mut self) -> RegGpio31IntMaskW<'_, GpioCfg31Spec> {
        RegGpio31IntMaskW::new(self, 22)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn reg_gpio_31_o(&mut self) -> RegGpio31OW<'_, GpioCfg31Spec> {
        RegGpio31OW::new(self, 24)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn reg_gpio_31_set(&mut self) -> RegGpio31SetW<'_, GpioCfg31Spec> {
        RegGpio31SetW::new(self, 25)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn reg_gpio_31_clr(&mut self) -> RegGpio31ClrW<'_, GpioCfg31Spec> {
        RegGpio31ClrW::new(self, 26)
    }
    #[doc = "Bits 30:31"]
    #[inline(always)]
    pub fn reg_gpio_31_mode(&mut self) -> RegGpio31ModeW<'_, GpioCfg31Spec> {
        RegGpio31ModeW::new(self, 30)
    }
}
#[doc = "gpio_cfg31 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg31::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg31::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpioCfg31Spec;
impl crate::RegisterSpec for GpioCfg31Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpio_cfg31::R`](R) reader structure"]
impl crate::Readable for GpioCfg31Spec {}
#[doc = "`write(|w| ..)` method takes [`gpio_cfg31::W`](W) writer structure"]
impl crate::Writable for GpioCfg31Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpio_cfg31 to value 0x0040_0b02"]
impl crate::Resettable for GpioCfg31Spec {
    const RESET_VALUE: u32 = 0x0040_0b02;
}
