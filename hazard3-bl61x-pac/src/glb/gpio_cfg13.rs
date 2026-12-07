#[doc = "Register `gpio_cfg13` reader"]
pub type R = crate::R<GpioCfg13Spec>;
#[doc = "Register `gpio_cfg13` writer"]
pub type W = crate::W<GpioCfg13Spec>;
#[doc = "Field `reg_gpio_13_ie` reader - "]
pub type RegGpio13IeR = crate::BitReader;
#[doc = "Field `reg_gpio_13_ie` writer - "]
pub type RegGpio13IeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_13_smt` reader - "]
pub type RegGpio13SmtR = crate::BitReader;
#[doc = "Field `reg_gpio_13_smt` writer - "]
pub type RegGpio13SmtW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_13_drv` reader - "]
pub type RegGpio13DrvR = crate::FieldReader;
#[doc = "Field `reg_gpio_13_drv` writer - "]
pub type RegGpio13DrvW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `reg_gpio_13_pu` reader - "]
pub type RegGpio13PuR = crate::BitReader;
#[doc = "Field `reg_gpio_13_pu` writer - "]
pub type RegGpio13PuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_13_pd` reader - "]
pub type RegGpio13PdR = crate::BitReader;
#[doc = "Field `reg_gpio_13_pd` writer - "]
pub type RegGpio13PdW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_13_oe` reader - "]
pub type RegGpio13OeR = crate::BitReader;
#[doc = "Field `reg_gpio_13_oe` writer - "]
pub type RegGpio13OeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_13_func_sel` reader - "]
pub type RegGpio13FuncSelR = crate::FieldReader;
#[doc = "Field `reg_gpio_13_func_sel` writer - "]
pub type RegGpio13FuncSelW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Field `reg_gpio_13_int_mode_set` reader - "]
pub type RegGpio13IntModeSetR = crate::FieldReader;
#[doc = "Field `reg_gpio_13_int_mode_set` writer - "]
pub type RegGpio13IntModeSetW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `reg_gpio_13_int_clr` reader - "]
pub type RegGpio13IntClrR = crate::BitReader;
#[doc = "Field `reg_gpio_13_int_clr` writer - "]
pub type RegGpio13IntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `gpio_13_int_stat` reader - "]
pub type Gpio13IntStatR = crate::BitReader;
#[doc = "Field `reg_gpio_13_int_mask` reader - "]
pub type RegGpio13IntMaskR = crate::BitReader;
#[doc = "Field `reg_gpio_13_int_mask` writer - "]
pub type RegGpio13IntMaskW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_13_o` reader - "]
pub type RegGpio13OR = crate::BitReader;
#[doc = "Field `reg_gpio_13_o` writer - "]
pub type RegGpio13OW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_13_set` reader - "]
pub type RegGpio13SetR = crate::BitReader;
#[doc = "Field `reg_gpio_13_set` writer - "]
pub type RegGpio13SetW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_13_clr` reader - "]
pub type RegGpio13ClrR = crate::BitReader;
#[doc = "Field `reg_gpio_13_clr` writer - "]
pub type RegGpio13ClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_13_i` reader - "]
pub type RegGpio13IR = crate::BitReader;
#[doc = "Field `reg_gpio_13_mode` reader - "]
pub type RegGpio13ModeR = crate::FieldReader;
#[doc = "Field `reg_gpio_13_mode` writer - "]
pub type RegGpio13ModeW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_13_ie(&self) -> RegGpio13IeR {
        RegGpio13IeR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_13_smt(&self) -> RegGpio13SmtR {
        RegGpio13SmtR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_13_drv(&self) -> RegGpio13DrvR {
        RegGpio13DrvR::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_13_pu(&self) -> RegGpio13PuR {
        RegGpio13PuR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_13_pd(&self) -> RegGpio13PdR {
        RegGpio13PdR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn reg_gpio_13_oe(&self) -> RegGpio13OeR {
        RegGpio13OeR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn reg_gpio_13_func_sel(&self) -> RegGpio13FuncSelR {
        RegGpio13FuncSelR::new(((self.bits >> 8) & 0x1f) as u8)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn reg_gpio_13_int_mode_set(&self) -> RegGpio13IntModeSetR {
        RegGpio13IntModeSetR::new(((self.bits >> 16) & 0x0f) as u8)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn reg_gpio_13_int_clr(&self) -> RegGpio13IntClrR {
        RegGpio13IntClrR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn gpio_13_int_stat(&self) -> Gpio13IntStatR {
        Gpio13IntStatR::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn reg_gpio_13_int_mask(&self) -> RegGpio13IntMaskR {
        RegGpio13IntMaskR::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn reg_gpio_13_o(&self) -> RegGpio13OR {
        RegGpio13OR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn reg_gpio_13_set(&self) -> RegGpio13SetR {
        RegGpio13SetR::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn reg_gpio_13_clr(&self) -> RegGpio13ClrR {
        RegGpio13ClrR::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn reg_gpio_13_i(&self) -> RegGpio13IR {
        RegGpio13IR::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bits 30:31"]
    #[inline(always)]
    pub fn reg_gpio_13_mode(&self) -> RegGpio13ModeR {
        RegGpio13ModeR::new(((self.bits >> 30) & 3) as u8)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_13_ie(&mut self) -> RegGpio13IeW<'_, GpioCfg13Spec> {
        RegGpio13IeW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_13_smt(&mut self) -> RegGpio13SmtW<'_, GpioCfg13Spec> {
        RegGpio13SmtW::new(self, 1)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_13_drv(&mut self) -> RegGpio13DrvW<'_, GpioCfg13Spec> {
        RegGpio13DrvW::new(self, 2)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_13_pu(&mut self) -> RegGpio13PuW<'_, GpioCfg13Spec> {
        RegGpio13PuW::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_13_pd(&mut self) -> RegGpio13PdW<'_, GpioCfg13Spec> {
        RegGpio13PdW::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn reg_gpio_13_oe(&mut self) -> RegGpio13OeW<'_, GpioCfg13Spec> {
        RegGpio13OeW::new(self, 6)
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn reg_gpio_13_func_sel(&mut self) -> RegGpio13FuncSelW<'_, GpioCfg13Spec> {
        RegGpio13FuncSelW::new(self, 8)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn reg_gpio_13_int_mode_set(&mut self) -> RegGpio13IntModeSetW<'_, GpioCfg13Spec> {
        RegGpio13IntModeSetW::new(self, 16)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn reg_gpio_13_int_clr(&mut self) -> RegGpio13IntClrW<'_, GpioCfg13Spec> {
        RegGpio13IntClrW::new(self, 20)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn reg_gpio_13_int_mask(&mut self) -> RegGpio13IntMaskW<'_, GpioCfg13Spec> {
        RegGpio13IntMaskW::new(self, 22)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn reg_gpio_13_o(&mut self) -> RegGpio13OW<'_, GpioCfg13Spec> {
        RegGpio13OW::new(self, 24)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn reg_gpio_13_set(&mut self) -> RegGpio13SetW<'_, GpioCfg13Spec> {
        RegGpio13SetW::new(self, 25)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn reg_gpio_13_clr(&mut self) -> RegGpio13ClrW<'_, GpioCfg13Spec> {
        RegGpio13ClrW::new(self, 26)
    }
    #[doc = "Bits 30:31"]
    #[inline(always)]
    pub fn reg_gpio_13_mode(&mut self) -> RegGpio13ModeW<'_, GpioCfg13Spec> {
        RegGpio13ModeW::new(self, 30)
    }
}
#[doc = "gpio_cfg13 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg13::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg13::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpioCfg13Spec;
impl crate::RegisterSpec for GpioCfg13Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpio_cfg13::R`](R) reader structure"]
impl crate::Readable for GpioCfg13Spec {}
#[doc = "`write(|w| ..)` method takes [`gpio_cfg13::W`](W) writer structure"]
impl crate::Writable for GpioCfg13Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpio_cfg13 to value 0x0040_0b02"]
impl crate::Resettable for GpioCfg13Spec {
    const RESET_VALUE: u32 = 0x0040_0b02;
}
