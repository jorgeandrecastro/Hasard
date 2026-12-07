#[doc = "Register `gpio_cfg11` reader"]
pub type R = crate::R<GpioCfg11Spec>;
#[doc = "Register `gpio_cfg11` writer"]
pub type W = crate::W<GpioCfg11Spec>;
#[doc = "Field `reg_gpio_11_ie` reader - "]
pub type RegGpio11IeR = crate::BitReader;
#[doc = "Field `reg_gpio_11_ie` writer - "]
pub type RegGpio11IeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_11_smt` reader - "]
pub type RegGpio11SmtR = crate::BitReader;
#[doc = "Field `reg_gpio_11_smt` writer - "]
pub type RegGpio11SmtW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_11_drv` reader - "]
pub type RegGpio11DrvR = crate::FieldReader;
#[doc = "Field `reg_gpio_11_drv` writer - "]
pub type RegGpio11DrvW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `reg_gpio_11_pu` reader - "]
pub type RegGpio11PuR = crate::BitReader;
#[doc = "Field `reg_gpio_11_pu` writer - "]
pub type RegGpio11PuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_11_pd` reader - "]
pub type RegGpio11PdR = crate::BitReader;
#[doc = "Field `reg_gpio_11_pd` writer - "]
pub type RegGpio11PdW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_11_oe` reader - "]
pub type RegGpio11OeR = crate::BitReader;
#[doc = "Field `reg_gpio_11_oe` writer - "]
pub type RegGpio11OeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_11_func_sel` reader - "]
pub type RegGpio11FuncSelR = crate::FieldReader;
#[doc = "Field `reg_gpio_11_func_sel` writer - "]
pub type RegGpio11FuncSelW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Field `reg_gpio_11_int_mode_set` reader - "]
pub type RegGpio11IntModeSetR = crate::FieldReader;
#[doc = "Field `reg_gpio_11_int_mode_set` writer - "]
pub type RegGpio11IntModeSetW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `reg_gpio_11_int_clr` reader - "]
pub type RegGpio11IntClrR = crate::BitReader;
#[doc = "Field `reg_gpio_11_int_clr` writer - "]
pub type RegGpio11IntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `gpio_11_int_stat` reader - "]
pub type Gpio11IntStatR = crate::BitReader;
#[doc = "Field `reg_gpio_11_int_mask` reader - "]
pub type RegGpio11IntMaskR = crate::BitReader;
#[doc = "Field `reg_gpio_11_int_mask` writer - "]
pub type RegGpio11IntMaskW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_11_o` reader - "]
pub type RegGpio11OR = crate::BitReader;
#[doc = "Field `reg_gpio_11_o` writer - "]
pub type RegGpio11OW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_11_set` reader - "]
pub type RegGpio11SetR = crate::BitReader;
#[doc = "Field `reg_gpio_11_set` writer - "]
pub type RegGpio11SetW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_11_clr` reader - "]
pub type RegGpio11ClrR = crate::BitReader;
#[doc = "Field `reg_gpio_11_clr` writer - "]
pub type RegGpio11ClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_11_i` reader - "]
pub type RegGpio11IR = crate::BitReader;
#[doc = "Field `reg_gpio_11_mode` reader - "]
pub type RegGpio11ModeR = crate::FieldReader;
#[doc = "Field `reg_gpio_11_mode` writer - "]
pub type RegGpio11ModeW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_11_ie(&self) -> RegGpio11IeR {
        RegGpio11IeR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_11_smt(&self) -> RegGpio11SmtR {
        RegGpio11SmtR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_11_drv(&self) -> RegGpio11DrvR {
        RegGpio11DrvR::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_11_pu(&self) -> RegGpio11PuR {
        RegGpio11PuR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_11_pd(&self) -> RegGpio11PdR {
        RegGpio11PdR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn reg_gpio_11_oe(&self) -> RegGpio11OeR {
        RegGpio11OeR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn reg_gpio_11_func_sel(&self) -> RegGpio11FuncSelR {
        RegGpio11FuncSelR::new(((self.bits >> 8) & 0x1f) as u8)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn reg_gpio_11_int_mode_set(&self) -> RegGpio11IntModeSetR {
        RegGpio11IntModeSetR::new(((self.bits >> 16) & 0x0f) as u8)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn reg_gpio_11_int_clr(&self) -> RegGpio11IntClrR {
        RegGpio11IntClrR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn gpio_11_int_stat(&self) -> Gpio11IntStatR {
        Gpio11IntStatR::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn reg_gpio_11_int_mask(&self) -> RegGpio11IntMaskR {
        RegGpio11IntMaskR::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn reg_gpio_11_o(&self) -> RegGpio11OR {
        RegGpio11OR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn reg_gpio_11_set(&self) -> RegGpio11SetR {
        RegGpio11SetR::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn reg_gpio_11_clr(&self) -> RegGpio11ClrR {
        RegGpio11ClrR::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn reg_gpio_11_i(&self) -> RegGpio11IR {
        RegGpio11IR::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bits 30:31"]
    #[inline(always)]
    pub fn reg_gpio_11_mode(&self) -> RegGpio11ModeR {
        RegGpio11ModeR::new(((self.bits >> 30) & 3) as u8)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_11_ie(&mut self) -> RegGpio11IeW<'_, GpioCfg11Spec> {
        RegGpio11IeW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_11_smt(&mut self) -> RegGpio11SmtW<'_, GpioCfg11Spec> {
        RegGpio11SmtW::new(self, 1)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_11_drv(&mut self) -> RegGpio11DrvW<'_, GpioCfg11Spec> {
        RegGpio11DrvW::new(self, 2)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_11_pu(&mut self) -> RegGpio11PuW<'_, GpioCfg11Spec> {
        RegGpio11PuW::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_11_pd(&mut self) -> RegGpio11PdW<'_, GpioCfg11Spec> {
        RegGpio11PdW::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn reg_gpio_11_oe(&mut self) -> RegGpio11OeW<'_, GpioCfg11Spec> {
        RegGpio11OeW::new(self, 6)
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn reg_gpio_11_func_sel(&mut self) -> RegGpio11FuncSelW<'_, GpioCfg11Spec> {
        RegGpio11FuncSelW::new(self, 8)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn reg_gpio_11_int_mode_set(&mut self) -> RegGpio11IntModeSetW<'_, GpioCfg11Spec> {
        RegGpio11IntModeSetW::new(self, 16)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn reg_gpio_11_int_clr(&mut self) -> RegGpio11IntClrW<'_, GpioCfg11Spec> {
        RegGpio11IntClrW::new(self, 20)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn reg_gpio_11_int_mask(&mut self) -> RegGpio11IntMaskW<'_, GpioCfg11Spec> {
        RegGpio11IntMaskW::new(self, 22)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn reg_gpio_11_o(&mut self) -> RegGpio11OW<'_, GpioCfg11Spec> {
        RegGpio11OW::new(self, 24)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn reg_gpio_11_set(&mut self) -> RegGpio11SetW<'_, GpioCfg11Spec> {
        RegGpio11SetW::new(self, 25)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn reg_gpio_11_clr(&mut self) -> RegGpio11ClrW<'_, GpioCfg11Spec> {
        RegGpio11ClrW::new(self, 26)
    }
    #[doc = "Bits 30:31"]
    #[inline(always)]
    pub fn reg_gpio_11_mode(&mut self) -> RegGpio11ModeW<'_, GpioCfg11Spec> {
        RegGpio11ModeW::new(self, 30)
    }
}
#[doc = "gpio_cfg11 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg11::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg11::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpioCfg11Spec;
impl crate::RegisterSpec for GpioCfg11Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpio_cfg11::R`](R) reader structure"]
impl crate::Readable for GpioCfg11Spec {}
#[doc = "`write(|w| ..)` method takes [`gpio_cfg11::W`](W) writer structure"]
impl crate::Writable for GpioCfg11Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpio_cfg11 to value 0x0040_0f03"]
impl crate::Resettable for GpioCfg11Spec {
    const RESET_VALUE: u32 = 0x0040_0f03;
}
