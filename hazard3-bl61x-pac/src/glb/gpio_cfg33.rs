#[doc = "Register `gpio_cfg33` reader"]
pub type R = crate::R<GpioCfg33Spec>;
#[doc = "Register `gpio_cfg33` writer"]
pub type W = crate::W<GpioCfg33Spec>;
#[doc = "Field `reg_gpio_33_ie` reader - "]
pub type RegGpio33IeR = crate::BitReader;
#[doc = "Field `reg_gpio_33_ie` writer - "]
pub type RegGpio33IeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_33_smt` reader - "]
pub type RegGpio33SmtR = crate::BitReader;
#[doc = "Field `reg_gpio_33_smt` writer - "]
pub type RegGpio33SmtW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_33_drv` reader - "]
pub type RegGpio33DrvR = crate::FieldReader;
#[doc = "Field `reg_gpio_33_drv` writer - "]
pub type RegGpio33DrvW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `reg_gpio_33_pu` reader - "]
pub type RegGpio33PuR = crate::BitReader;
#[doc = "Field `reg_gpio_33_pu` writer - "]
pub type RegGpio33PuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_33_pd` reader - "]
pub type RegGpio33PdR = crate::BitReader;
#[doc = "Field `reg_gpio_33_pd` writer - "]
pub type RegGpio33PdW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_33_oe` reader - "]
pub type RegGpio33OeR = crate::BitReader;
#[doc = "Field `reg_gpio_33_oe` writer - "]
pub type RegGpio33OeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_33_func_sel` reader - "]
pub type RegGpio33FuncSelR = crate::FieldReader;
#[doc = "Field `reg_gpio_33_func_sel` writer - "]
pub type RegGpio33FuncSelW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Field `reg_gpio_33_int_mode_set` reader - "]
pub type RegGpio33IntModeSetR = crate::FieldReader;
#[doc = "Field `reg_gpio_33_int_mode_set` writer - "]
pub type RegGpio33IntModeSetW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `reg_gpio_33_int_clr` reader - "]
pub type RegGpio33IntClrR = crate::BitReader;
#[doc = "Field `reg_gpio_33_int_clr` writer - "]
pub type RegGpio33IntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `gpio_33_int_stat` reader - "]
pub type Gpio33IntStatR = crate::BitReader;
#[doc = "Field `reg_gpio_33_int_mask` reader - "]
pub type RegGpio33IntMaskR = crate::BitReader;
#[doc = "Field `reg_gpio_33_int_mask` writer - "]
pub type RegGpio33IntMaskW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_33_o` reader - "]
pub type RegGpio33OR = crate::BitReader;
#[doc = "Field `reg_gpio_33_o` writer - "]
pub type RegGpio33OW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_33_set` reader - "]
pub type RegGpio33SetR = crate::BitReader;
#[doc = "Field `reg_gpio_33_set` writer - "]
pub type RegGpio33SetW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_33_clr` reader - "]
pub type RegGpio33ClrR = crate::BitReader;
#[doc = "Field `reg_gpio_33_clr` writer - "]
pub type RegGpio33ClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_33_i` reader - "]
pub type RegGpio33IR = crate::BitReader;
#[doc = "Field `reg_gpio_33_mode` reader - "]
pub type RegGpio33ModeR = crate::FieldReader;
#[doc = "Field `reg_gpio_33_mode` writer - "]
pub type RegGpio33ModeW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_33_ie(&self) -> RegGpio33IeR {
        RegGpio33IeR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_33_smt(&self) -> RegGpio33SmtR {
        RegGpio33SmtR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_33_drv(&self) -> RegGpio33DrvR {
        RegGpio33DrvR::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_33_pu(&self) -> RegGpio33PuR {
        RegGpio33PuR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_33_pd(&self) -> RegGpio33PdR {
        RegGpio33PdR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn reg_gpio_33_oe(&self) -> RegGpio33OeR {
        RegGpio33OeR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn reg_gpio_33_func_sel(&self) -> RegGpio33FuncSelR {
        RegGpio33FuncSelR::new(((self.bits >> 8) & 0x1f) as u8)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn reg_gpio_33_int_mode_set(&self) -> RegGpio33IntModeSetR {
        RegGpio33IntModeSetR::new(((self.bits >> 16) & 0x0f) as u8)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn reg_gpio_33_int_clr(&self) -> RegGpio33IntClrR {
        RegGpio33IntClrR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn gpio_33_int_stat(&self) -> Gpio33IntStatR {
        Gpio33IntStatR::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn reg_gpio_33_int_mask(&self) -> RegGpio33IntMaskR {
        RegGpio33IntMaskR::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn reg_gpio_33_o(&self) -> RegGpio33OR {
        RegGpio33OR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn reg_gpio_33_set(&self) -> RegGpio33SetR {
        RegGpio33SetR::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn reg_gpio_33_clr(&self) -> RegGpio33ClrR {
        RegGpio33ClrR::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn reg_gpio_33_i(&self) -> RegGpio33IR {
        RegGpio33IR::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bits 30:31"]
    #[inline(always)]
    pub fn reg_gpio_33_mode(&self) -> RegGpio33ModeR {
        RegGpio33ModeR::new(((self.bits >> 30) & 3) as u8)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_33_ie(&mut self) -> RegGpio33IeW<'_, GpioCfg33Spec> {
        RegGpio33IeW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_33_smt(&mut self) -> RegGpio33SmtW<'_, GpioCfg33Spec> {
        RegGpio33SmtW::new(self, 1)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_33_drv(&mut self) -> RegGpio33DrvW<'_, GpioCfg33Spec> {
        RegGpio33DrvW::new(self, 2)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_33_pu(&mut self) -> RegGpio33PuW<'_, GpioCfg33Spec> {
        RegGpio33PuW::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_33_pd(&mut self) -> RegGpio33PdW<'_, GpioCfg33Spec> {
        RegGpio33PdW::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn reg_gpio_33_oe(&mut self) -> RegGpio33OeW<'_, GpioCfg33Spec> {
        RegGpio33OeW::new(self, 6)
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn reg_gpio_33_func_sel(&mut self) -> RegGpio33FuncSelW<'_, GpioCfg33Spec> {
        RegGpio33FuncSelW::new(self, 8)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn reg_gpio_33_int_mode_set(&mut self) -> RegGpio33IntModeSetW<'_, GpioCfg33Spec> {
        RegGpio33IntModeSetW::new(self, 16)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn reg_gpio_33_int_clr(&mut self) -> RegGpio33IntClrW<'_, GpioCfg33Spec> {
        RegGpio33IntClrW::new(self, 20)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn reg_gpio_33_int_mask(&mut self) -> RegGpio33IntMaskW<'_, GpioCfg33Spec> {
        RegGpio33IntMaskW::new(self, 22)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn reg_gpio_33_o(&mut self) -> RegGpio33OW<'_, GpioCfg33Spec> {
        RegGpio33OW::new(self, 24)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn reg_gpio_33_set(&mut self) -> RegGpio33SetW<'_, GpioCfg33Spec> {
        RegGpio33SetW::new(self, 25)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn reg_gpio_33_clr(&mut self) -> RegGpio33ClrW<'_, GpioCfg33Spec> {
        RegGpio33ClrW::new(self, 26)
    }
    #[doc = "Bits 30:31"]
    #[inline(always)]
    pub fn reg_gpio_33_mode(&mut self) -> RegGpio33ModeW<'_, GpioCfg33Spec> {
        RegGpio33ModeW::new(self, 30)
    }
}
#[doc = "gpio_cfg33 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg33::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg33::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpioCfg33Spec;
impl crate::RegisterSpec for GpioCfg33Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpio_cfg33::R`](R) reader structure"]
impl crate::Readable for GpioCfg33Spec {}
#[doc = "`write(|w| ..)` method takes [`gpio_cfg33::W`](W) writer structure"]
impl crate::Writable for GpioCfg33Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpio_cfg33 to value 0x0040_0b02"]
impl crate::Resettable for GpioCfg33Spec {
    const RESET_VALUE: u32 = 0x0040_0b02;
}
