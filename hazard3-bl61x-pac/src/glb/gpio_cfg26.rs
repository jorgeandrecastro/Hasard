#[doc = "Register `gpio_cfg26` reader"]
pub type R = crate::R<GpioCfg26Spec>;
#[doc = "Register `gpio_cfg26` writer"]
pub type W = crate::W<GpioCfg26Spec>;
#[doc = "Field `reg_gpio_26_ie` reader - "]
pub type RegGpio26IeR = crate::BitReader;
#[doc = "Field `reg_gpio_26_ie` writer - "]
pub type RegGpio26IeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_26_smt` reader - "]
pub type RegGpio26SmtR = crate::BitReader;
#[doc = "Field `reg_gpio_26_smt` writer - "]
pub type RegGpio26SmtW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_26_drv` reader - "]
pub type RegGpio26DrvR = crate::FieldReader;
#[doc = "Field `reg_gpio_26_drv` writer - "]
pub type RegGpio26DrvW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `reg_gpio_26_pu` reader - "]
pub type RegGpio26PuR = crate::BitReader;
#[doc = "Field `reg_gpio_26_pu` writer - "]
pub type RegGpio26PuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_26_pd` reader - "]
pub type RegGpio26PdR = crate::BitReader;
#[doc = "Field `reg_gpio_26_pd` writer - "]
pub type RegGpio26PdW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_26_oe` reader - "]
pub type RegGpio26OeR = crate::BitReader;
#[doc = "Field `reg_gpio_26_oe` writer - "]
pub type RegGpio26OeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_26_func_sel` reader - "]
pub type RegGpio26FuncSelR = crate::FieldReader;
#[doc = "Field `reg_gpio_26_func_sel` writer - "]
pub type RegGpio26FuncSelW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Field `reg_gpio_26_int_mode_set` reader - "]
pub type RegGpio26IntModeSetR = crate::FieldReader;
#[doc = "Field `reg_gpio_26_int_mode_set` writer - "]
pub type RegGpio26IntModeSetW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `reg_gpio_26_int_clr` reader - "]
pub type RegGpio26IntClrR = crate::BitReader;
#[doc = "Field `reg_gpio_26_int_clr` writer - "]
pub type RegGpio26IntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `gpio_26_int_stat` reader - "]
pub type Gpio26IntStatR = crate::BitReader;
#[doc = "Field `reg_gpio_26_int_mask` reader - "]
pub type RegGpio26IntMaskR = crate::BitReader;
#[doc = "Field `reg_gpio_26_int_mask` writer - "]
pub type RegGpio26IntMaskW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_26_o` reader - "]
pub type RegGpio26OR = crate::BitReader;
#[doc = "Field `reg_gpio_26_o` writer - "]
pub type RegGpio26OW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_26_set` reader - "]
pub type RegGpio26SetR = crate::BitReader;
#[doc = "Field `reg_gpio_26_set` writer - "]
pub type RegGpio26SetW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_26_clr` reader - "]
pub type RegGpio26ClrR = crate::BitReader;
#[doc = "Field `reg_gpio_26_clr` writer - "]
pub type RegGpio26ClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_26_i` reader - "]
pub type RegGpio26IR = crate::BitReader;
#[doc = "Field `reg_gpio_26_mode` reader - "]
pub type RegGpio26ModeR = crate::FieldReader;
#[doc = "Field `reg_gpio_26_mode` writer - "]
pub type RegGpio26ModeW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_26_ie(&self) -> RegGpio26IeR {
        RegGpio26IeR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_26_smt(&self) -> RegGpio26SmtR {
        RegGpio26SmtR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_26_drv(&self) -> RegGpio26DrvR {
        RegGpio26DrvR::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_26_pu(&self) -> RegGpio26PuR {
        RegGpio26PuR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_26_pd(&self) -> RegGpio26PdR {
        RegGpio26PdR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn reg_gpio_26_oe(&self) -> RegGpio26OeR {
        RegGpio26OeR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn reg_gpio_26_func_sel(&self) -> RegGpio26FuncSelR {
        RegGpio26FuncSelR::new(((self.bits >> 8) & 0x1f) as u8)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn reg_gpio_26_int_mode_set(&self) -> RegGpio26IntModeSetR {
        RegGpio26IntModeSetR::new(((self.bits >> 16) & 0x0f) as u8)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn reg_gpio_26_int_clr(&self) -> RegGpio26IntClrR {
        RegGpio26IntClrR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn gpio_26_int_stat(&self) -> Gpio26IntStatR {
        Gpio26IntStatR::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn reg_gpio_26_int_mask(&self) -> RegGpio26IntMaskR {
        RegGpio26IntMaskR::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn reg_gpio_26_o(&self) -> RegGpio26OR {
        RegGpio26OR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn reg_gpio_26_set(&self) -> RegGpio26SetR {
        RegGpio26SetR::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn reg_gpio_26_clr(&self) -> RegGpio26ClrR {
        RegGpio26ClrR::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn reg_gpio_26_i(&self) -> RegGpio26IR {
        RegGpio26IR::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bits 30:31"]
    #[inline(always)]
    pub fn reg_gpio_26_mode(&self) -> RegGpio26ModeR {
        RegGpio26ModeR::new(((self.bits >> 30) & 3) as u8)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_26_ie(&mut self) -> RegGpio26IeW<'_, GpioCfg26Spec> {
        RegGpio26IeW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_26_smt(&mut self) -> RegGpio26SmtW<'_, GpioCfg26Spec> {
        RegGpio26SmtW::new(self, 1)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_26_drv(&mut self) -> RegGpio26DrvW<'_, GpioCfg26Spec> {
        RegGpio26DrvW::new(self, 2)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_26_pu(&mut self) -> RegGpio26PuW<'_, GpioCfg26Spec> {
        RegGpio26PuW::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_26_pd(&mut self) -> RegGpio26PdW<'_, GpioCfg26Spec> {
        RegGpio26PdW::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn reg_gpio_26_oe(&mut self) -> RegGpio26OeW<'_, GpioCfg26Spec> {
        RegGpio26OeW::new(self, 6)
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn reg_gpio_26_func_sel(&mut self) -> RegGpio26FuncSelW<'_, GpioCfg26Spec> {
        RegGpio26FuncSelW::new(self, 8)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn reg_gpio_26_int_mode_set(&mut self) -> RegGpio26IntModeSetW<'_, GpioCfg26Spec> {
        RegGpio26IntModeSetW::new(self, 16)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn reg_gpio_26_int_clr(&mut self) -> RegGpio26IntClrW<'_, GpioCfg26Spec> {
        RegGpio26IntClrW::new(self, 20)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn reg_gpio_26_int_mask(&mut self) -> RegGpio26IntMaskW<'_, GpioCfg26Spec> {
        RegGpio26IntMaskW::new(self, 22)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn reg_gpio_26_o(&mut self) -> RegGpio26OW<'_, GpioCfg26Spec> {
        RegGpio26OW::new(self, 24)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn reg_gpio_26_set(&mut self) -> RegGpio26SetW<'_, GpioCfg26Spec> {
        RegGpio26SetW::new(self, 25)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn reg_gpio_26_clr(&mut self) -> RegGpio26ClrW<'_, GpioCfg26Spec> {
        RegGpio26ClrW::new(self, 26)
    }
    #[doc = "Bits 30:31"]
    #[inline(always)]
    pub fn reg_gpio_26_mode(&mut self) -> RegGpio26ModeW<'_, GpioCfg26Spec> {
        RegGpio26ModeW::new(self, 30)
    }
}
#[doc = "gpio_cfg26 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg26::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg26::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpioCfg26Spec;
impl crate::RegisterSpec for GpioCfg26Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpio_cfg26::R`](R) reader structure"]
impl crate::Readable for GpioCfg26Spec {}
#[doc = "`write(|w| ..)` method takes [`gpio_cfg26::W`](W) writer structure"]
impl crate::Writable for GpioCfg26Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpio_cfg26 to value 0x0040_0b02"]
impl crate::Resettable for GpioCfg26Spec {
    const RESET_VALUE: u32 = 0x0040_0b02;
}
