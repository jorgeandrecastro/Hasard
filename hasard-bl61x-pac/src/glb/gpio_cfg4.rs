#[doc = "Register `gpio_cfg4` reader"]
pub type R = crate::R<GpioCfg4Spec>;
#[doc = "Register `gpio_cfg4` writer"]
pub type W = crate::W<GpioCfg4Spec>;
#[doc = "Field `reg_gpio_4_ie` reader - "]
pub type RegGpio4IeR = crate::BitReader;
#[doc = "Field `reg_gpio_4_ie` writer - "]
pub type RegGpio4IeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_4_smt` reader - "]
pub type RegGpio4SmtR = crate::BitReader;
#[doc = "Field `reg_gpio_4_smt` writer - "]
pub type RegGpio4SmtW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_4_drv` reader - "]
pub type RegGpio4DrvR = crate::FieldReader;
#[doc = "Field `reg_gpio_4_drv` writer - "]
pub type RegGpio4DrvW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `reg_gpio_4_pu` reader - "]
pub type RegGpio4PuR = crate::BitReader;
#[doc = "Field `reg_gpio_4_pu` writer - "]
pub type RegGpio4PuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_4_pd` reader - "]
pub type RegGpio4PdR = crate::BitReader;
#[doc = "Field `reg_gpio_4_pd` writer - "]
pub type RegGpio4PdW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_4_oe` reader - "]
pub type RegGpio4OeR = crate::BitReader;
#[doc = "Field `reg_gpio_4_oe` writer - "]
pub type RegGpio4OeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_4_func_sel` reader - "]
pub type RegGpio4FuncSelR = crate::FieldReader;
#[doc = "Field `reg_gpio_4_func_sel` writer - "]
pub type RegGpio4FuncSelW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Field `reg_gpio_4_int_mode_set` reader - "]
pub type RegGpio4IntModeSetR = crate::FieldReader;
#[doc = "Field `reg_gpio_4_int_mode_set` writer - "]
pub type RegGpio4IntModeSetW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `reg_gpio_4_int_clr` reader - "]
pub type RegGpio4IntClrR = crate::BitReader;
#[doc = "Field `reg_gpio_4_int_clr` writer - "]
pub type RegGpio4IntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `gpio_4_int_stat` reader - "]
pub type Gpio4IntStatR = crate::BitReader;
#[doc = "Field `reg_gpio_4_int_mask` reader - "]
pub type RegGpio4IntMaskR = crate::BitReader;
#[doc = "Field `reg_gpio_4_int_mask` writer - "]
pub type RegGpio4IntMaskW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_4_o` reader - "]
pub type RegGpio4OR = crate::BitReader;
#[doc = "Field `reg_gpio_4_o` writer - "]
pub type RegGpio4OW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_4_set` reader - "]
pub type RegGpio4SetR = crate::BitReader;
#[doc = "Field `reg_gpio_4_set` writer - "]
pub type RegGpio4SetW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_4_clr` reader - "]
pub type RegGpio4ClrR = crate::BitReader;
#[doc = "Field `reg_gpio_4_clr` writer - "]
pub type RegGpio4ClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_4_i` reader - "]
pub type RegGpio4IR = crate::BitReader;
#[doc = "Field `reg_gpio_4_mode` reader - "]
pub type RegGpio4ModeR = crate::FieldReader;
#[doc = "Field `reg_gpio_4_mode` writer - "]
pub type RegGpio4ModeW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_4_ie(&self) -> RegGpio4IeR {
        RegGpio4IeR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_4_smt(&self) -> RegGpio4SmtR {
        RegGpio4SmtR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_4_drv(&self) -> RegGpio4DrvR {
        RegGpio4DrvR::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_4_pu(&self) -> RegGpio4PuR {
        RegGpio4PuR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_4_pd(&self) -> RegGpio4PdR {
        RegGpio4PdR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn reg_gpio_4_oe(&self) -> RegGpio4OeR {
        RegGpio4OeR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn reg_gpio_4_func_sel(&self) -> RegGpio4FuncSelR {
        RegGpio4FuncSelR::new(((self.bits >> 8) & 0x1f) as u8)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn reg_gpio_4_int_mode_set(&self) -> RegGpio4IntModeSetR {
        RegGpio4IntModeSetR::new(((self.bits >> 16) & 0x0f) as u8)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn reg_gpio_4_int_clr(&self) -> RegGpio4IntClrR {
        RegGpio4IntClrR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn gpio_4_int_stat(&self) -> Gpio4IntStatR {
        Gpio4IntStatR::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn reg_gpio_4_int_mask(&self) -> RegGpio4IntMaskR {
        RegGpio4IntMaskR::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn reg_gpio_4_o(&self) -> RegGpio4OR {
        RegGpio4OR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn reg_gpio_4_set(&self) -> RegGpio4SetR {
        RegGpio4SetR::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn reg_gpio_4_clr(&self) -> RegGpio4ClrR {
        RegGpio4ClrR::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn reg_gpio_4_i(&self) -> RegGpio4IR {
        RegGpio4IR::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bits 30:31"]
    #[inline(always)]
    pub fn reg_gpio_4_mode(&self) -> RegGpio4ModeR {
        RegGpio4ModeR::new(((self.bits >> 30) & 3) as u8)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_4_ie(&mut self) -> RegGpio4IeW<'_, GpioCfg4Spec> {
        RegGpio4IeW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_4_smt(&mut self) -> RegGpio4SmtW<'_, GpioCfg4Spec> {
        RegGpio4SmtW::new(self, 1)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_4_drv(&mut self) -> RegGpio4DrvW<'_, GpioCfg4Spec> {
        RegGpio4DrvW::new(self, 2)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_4_pu(&mut self) -> RegGpio4PuW<'_, GpioCfg4Spec> {
        RegGpio4PuW::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_4_pd(&mut self) -> RegGpio4PdW<'_, GpioCfg4Spec> {
        RegGpio4PdW::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn reg_gpio_4_oe(&mut self) -> RegGpio4OeW<'_, GpioCfg4Spec> {
        RegGpio4OeW::new(self, 6)
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn reg_gpio_4_func_sel(&mut self) -> RegGpio4FuncSelW<'_, GpioCfg4Spec> {
        RegGpio4FuncSelW::new(self, 8)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn reg_gpio_4_int_mode_set(&mut self) -> RegGpio4IntModeSetW<'_, GpioCfg4Spec> {
        RegGpio4IntModeSetW::new(self, 16)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn reg_gpio_4_int_clr(&mut self) -> RegGpio4IntClrW<'_, GpioCfg4Spec> {
        RegGpio4IntClrW::new(self, 20)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn reg_gpio_4_int_mask(&mut self) -> RegGpio4IntMaskW<'_, GpioCfg4Spec> {
        RegGpio4IntMaskW::new(self, 22)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn reg_gpio_4_o(&mut self) -> RegGpio4OW<'_, GpioCfg4Spec> {
        RegGpio4OW::new(self, 24)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn reg_gpio_4_set(&mut self) -> RegGpio4SetW<'_, GpioCfg4Spec> {
        RegGpio4SetW::new(self, 25)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn reg_gpio_4_clr(&mut self) -> RegGpio4ClrW<'_, GpioCfg4Spec> {
        RegGpio4ClrW::new(self, 26)
    }
    #[doc = "Bits 30:31"]
    #[inline(always)]
    pub fn reg_gpio_4_mode(&mut self) -> RegGpio4ModeW<'_, GpioCfg4Spec> {
        RegGpio4ModeW::new(self, 30)
    }
}
#[doc = "gpio_cfg4 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg4::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg4::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpioCfg4Spec;
impl crate::RegisterSpec for GpioCfg4Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpio_cfg4::R`](R) reader structure"]
impl crate::Readable for GpioCfg4Spec {}
#[doc = "`write(|w| ..)` method takes [`gpio_cfg4::W`](W) writer structure"]
impl crate::Writable for GpioCfg4Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpio_cfg4 to value 0x0040_0b02"]
impl crate::Resettable for GpioCfg4Spec {
    const RESET_VALUE: u32 = 0x0040_0b02;
}
