#[doc = "Register `gpio_cfg0` reader"]
pub type R = crate::R<GpioCfg0Spec>;
#[doc = "Register `gpio_cfg0` writer"]
pub type W = crate::W<GpioCfg0Spec>;
#[doc = "Field `reg_gpio_0_ie` reader - "]
pub type RegGpio0IeR = crate::BitReader;
#[doc = "Field `reg_gpio_0_ie` writer - "]
pub type RegGpio0IeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_0_smt` reader - "]
pub type RegGpio0SmtR = crate::BitReader;
#[doc = "Field `reg_gpio_0_smt` writer - "]
pub type RegGpio0SmtW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_0_drv` reader - "]
pub type RegGpio0DrvR = crate::FieldReader;
#[doc = "Field `reg_gpio_0_drv` writer - "]
pub type RegGpio0DrvW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `reg_gpio_0_pu` reader - "]
pub type RegGpio0PuR = crate::BitReader;
#[doc = "Field `reg_gpio_0_pu` writer - "]
pub type RegGpio0PuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_0_pd` reader - "]
pub type RegGpio0PdR = crate::BitReader;
#[doc = "Field `reg_gpio_0_pd` writer - "]
pub type RegGpio0PdW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_0_oe` reader - "]
pub type RegGpio0OeR = crate::BitReader;
#[doc = "Field `reg_gpio_0_oe` writer - "]
pub type RegGpio0OeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_0_func_sel` reader - "]
pub type RegGpio0FuncSelR = crate::FieldReader;
#[doc = "Field `reg_gpio_0_func_sel` writer - "]
pub type RegGpio0FuncSelW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Field `reg_gpio_0_int_mode_set` reader - "]
pub type RegGpio0IntModeSetR = crate::FieldReader;
#[doc = "Field `reg_gpio_0_int_mode_set` writer - "]
pub type RegGpio0IntModeSetW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `reg_gpio_0_int_clr` reader - "]
pub type RegGpio0IntClrR = crate::BitReader;
#[doc = "Field `reg_gpio_0_int_clr` writer - "]
pub type RegGpio0IntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `gpio_0_int_stat` reader - "]
pub type Gpio0IntStatR = crate::BitReader;
#[doc = "Field `reg_gpio_0_int_mask` reader - "]
pub type RegGpio0IntMaskR = crate::BitReader;
#[doc = "Field `reg_gpio_0_int_mask` writer - "]
pub type RegGpio0IntMaskW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_0_o` reader - "]
pub type RegGpio0OR = crate::BitReader;
#[doc = "Field `reg_gpio_0_o` writer - "]
pub type RegGpio0OW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_0_set` reader - "]
pub type RegGpio0SetR = crate::BitReader;
#[doc = "Field `reg_gpio_0_set` writer - "]
pub type RegGpio0SetW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_0_clr` reader - "]
pub type RegGpio0ClrR = crate::BitReader;
#[doc = "Field `reg_gpio_0_clr` writer - "]
pub type RegGpio0ClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_0_i` reader - "]
pub type RegGpio0IR = crate::BitReader;
#[doc = "Field `reg_gpio_0_mode` reader - "]
pub type RegGpio0ModeR = crate::FieldReader;
#[doc = "Field `reg_gpio_0_mode` writer - "]
pub type RegGpio0ModeW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_0_ie(&self) -> RegGpio0IeR {
        RegGpio0IeR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_0_smt(&self) -> RegGpio0SmtR {
        RegGpio0SmtR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_0_drv(&self) -> RegGpio0DrvR {
        RegGpio0DrvR::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_0_pu(&self) -> RegGpio0PuR {
        RegGpio0PuR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_0_pd(&self) -> RegGpio0PdR {
        RegGpio0PdR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn reg_gpio_0_oe(&self) -> RegGpio0OeR {
        RegGpio0OeR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn reg_gpio_0_func_sel(&self) -> RegGpio0FuncSelR {
        RegGpio0FuncSelR::new(((self.bits >> 8) & 0x1f) as u8)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn reg_gpio_0_int_mode_set(&self) -> RegGpio0IntModeSetR {
        RegGpio0IntModeSetR::new(((self.bits >> 16) & 0x0f) as u8)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn reg_gpio_0_int_clr(&self) -> RegGpio0IntClrR {
        RegGpio0IntClrR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn gpio_0_int_stat(&self) -> Gpio0IntStatR {
        Gpio0IntStatR::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn reg_gpio_0_int_mask(&self) -> RegGpio0IntMaskR {
        RegGpio0IntMaskR::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn reg_gpio_0_o(&self) -> RegGpio0OR {
        RegGpio0OR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn reg_gpio_0_set(&self) -> RegGpio0SetR {
        RegGpio0SetR::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn reg_gpio_0_clr(&self) -> RegGpio0ClrR {
        RegGpio0ClrR::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn reg_gpio_0_i(&self) -> RegGpio0IR {
        RegGpio0IR::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bits 30:31"]
    #[inline(always)]
    pub fn reg_gpio_0_mode(&self) -> RegGpio0ModeR {
        RegGpio0ModeR::new(((self.bits >> 30) & 3) as u8)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_0_ie(&mut self) -> RegGpio0IeW<'_, GpioCfg0Spec> {
        RegGpio0IeW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_0_smt(&mut self) -> RegGpio0SmtW<'_, GpioCfg0Spec> {
        RegGpio0SmtW::new(self, 1)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_0_drv(&mut self) -> RegGpio0DrvW<'_, GpioCfg0Spec> {
        RegGpio0DrvW::new(self, 2)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_0_pu(&mut self) -> RegGpio0PuW<'_, GpioCfg0Spec> {
        RegGpio0PuW::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_0_pd(&mut self) -> RegGpio0PdW<'_, GpioCfg0Spec> {
        RegGpio0PdW::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn reg_gpio_0_oe(&mut self) -> RegGpio0OeW<'_, GpioCfg0Spec> {
        RegGpio0OeW::new(self, 6)
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn reg_gpio_0_func_sel(&mut self) -> RegGpio0FuncSelW<'_, GpioCfg0Spec> {
        RegGpio0FuncSelW::new(self, 8)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn reg_gpio_0_int_mode_set(&mut self) -> RegGpio0IntModeSetW<'_, GpioCfg0Spec> {
        RegGpio0IntModeSetW::new(self, 16)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn reg_gpio_0_int_clr(&mut self) -> RegGpio0IntClrW<'_, GpioCfg0Spec> {
        RegGpio0IntClrW::new(self, 20)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn reg_gpio_0_int_mask(&mut self) -> RegGpio0IntMaskW<'_, GpioCfg0Spec> {
        RegGpio0IntMaskW::new(self, 22)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn reg_gpio_0_o(&mut self) -> RegGpio0OW<'_, GpioCfg0Spec> {
        RegGpio0OW::new(self, 24)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn reg_gpio_0_set(&mut self) -> RegGpio0SetW<'_, GpioCfg0Spec> {
        RegGpio0SetW::new(self, 25)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn reg_gpio_0_clr(&mut self) -> RegGpio0ClrW<'_, GpioCfg0Spec> {
        RegGpio0ClrW::new(self, 26)
    }
    #[doc = "Bits 30:31"]
    #[inline(always)]
    pub fn reg_gpio_0_mode(&mut self) -> RegGpio0ModeW<'_, GpioCfg0Spec> {
        RegGpio0ModeW::new(self, 30)
    }
}
#[doc = "gpio_cfg0 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpioCfg0Spec;
impl crate::RegisterSpec for GpioCfg0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpio_cfg0::R`](R) reader structure"]
impl crate::Readable for GpioCfg0Spec {}
#[doc = "`write(|w| ..)` method takes [`gpio_cfg0::W`](W) writer structure"]
impl crate::Writable for GpioCfg0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpio_cfg0 to value 0x0040_0b02"]
impl crate::Resettable for GpioCfg0Spec {
    const RESET_VALUE: u32 = 0x0040_0b02;
}
