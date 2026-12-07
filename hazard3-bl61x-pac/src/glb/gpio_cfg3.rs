#[doc = "Register `gpio_cfg3` reader"]
pub type R = crate::R<GpioCfg3Spec>;
#[doc = "Register `gpio_cfg3` writer"]
pub type W = crate::W<GpioCfg3Spec>;
#[doc = "Field `reg_gpio_3_ie` reader - "]
pub type RegGpio3IeR = crate::BitReader;
#[doc = "Field `reg_gpio_3_ie` writer - "]
pub type RegGpio3IeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_3_smt` reader - "]
pub type RegGpio3SmtR = crate::BitReader;
#[doc = "Field `reg_gpio_3_smt` writer - "]
pub type RegGpio3SmtW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_3_drv` reader - "]
pub type RegGpio3DrvR = crate::FieldReader;
#[doc = "Field `reg_gpio_3_drv` writer - "]
pub type RegGpio3DrvW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `reg_gpio_3_pu` reader - "]
pub type RegGpio3PuR = crate::BitReader;
#[doc = "Field `reg_gpio_3_pu` writer - "]
pub type RegGpio3PuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_3_pd` reader - "]
pub type RegGpio3PdR = crate::BitReader;
#[doc = "Field `reg_gpio_3_pd` writer - "]
pub type RegGpio3PdW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_3_oe` reader - "]
pub type RegGpio3OeR = crate::BitReader;
#[doc = "Field `reg_gpio_3_oe` writer - "]
pub type RegGpio3OeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_3_func_sel` reader - "]
pub type RegGpio3FuncSelR = crate::FieldReader;
#[doc = "Field `reg_gpio_3_func_sel` writer - "]
pub type RegGpio3FuncSelW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Field `reg_gpio_3_int_mode_set` reader - "]
pub type RegGpio3IntModeSetR = crate::FieldReader;
#[doc = "Field `reg_gpio_3_int_mode_set` writer - "]
pub type RegGpio3IntModeSetW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `reg_gpio_3_int_clr` reader - "]
pub type RegGpio3IntClrR = crate::BitReader;
#[doc = "Field `reg_gpio_3_int_clr` writer - "]
pub type RegGpio3IntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `gpio_3_int_stat` reader - "]
pub type Gpio3IntStatR = crate::BitReader;
#[doc = "Field `reg_gpio_3_int_mask` reader - "]
pub type RegGpio3IntMaskR = crate::BitReader;
#[doc = "Field `reg_gpio_3_int_mask` writer - "]
pub type RegGpio3IntMaskW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_3_o` reader - "]
pub type RegGpio3OR = crate::BitReader;
#[doc = "Field `reg_gpio_3_o` writer - "]
pub type RegGpio3OW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_3_set` reader - "]
pub type RegGpio3SetR = crate::BitReader;
#[doc = "Field `reg_gpio_3_set` writer - "]
pub type RegGpio3SetW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_3_clr` reader - "]
pub type RegGpio3ClrR = crate::BitReader;
#[doc = "Field `reg_gpio_3_clr` writer - "]
pub type RegGpio3ClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_3_i` reader - "]
pub type RegGpio3IR = crate::BitReader;
#[doc = "Field `reg_gpio_3_mode` reader - "]
pub type RegGpio3ModeR = crate::FieldReader;
#[doc = "Field `reg_gpio_3_mode` writer - "]
pub type RegGpio3ModeW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_3_ie(&self) -> RegGpio3IeR {
        RegGpio3IeR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_3_smt(&self) -> RegGpio3SmtR {
        RegGpio3SmtR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_3_drv(&self) -> RegGpio3DrvR {
        RegGpio3DrvR::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_3_pu(&self) -> RegGpio3PuR {
        RegGpio3PuR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_3_pd(&self) -> RegGpio3PdR {
        RegGpio3PdR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn reg_gpio_3_oe(&self) -> RegGpio3OeR {
        RegGpio3OeR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn reg_gpio_3_func_sel(&self) -> RegGpio3FuncSelR {
        RegGpio3FuncSelR::new(((self.bits >> 8) & 0x1f) as u8)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn reg_gpio_3_int_mode_set(&self) -> RegGpio3IntModeSetR {
        RegGpio3IntModeSetR::new(((self.bits >> 16) & 0x0f) as u8)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn reg_gpio_3_int_clr(&self) -> RegGpio3IntClrR {
        RegGpio3IntClrR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn gpio_3_int_stat(&self) -> Gpio3IntStatR {
        Gpio3IntStatR::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn reg_gpio_3_int_mask(&self) -> RegGpio3IntMaskR {
        RegGpio3IntMaskR::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn reg_gpio_3_o(&self) -> RegGpio3OR {
        RegGpio3OR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn reg_gpio_3_set(&self) -> RegGpio3SetR {
        RegGpio3SetR::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn reg_gpio_3_clr(&self) -> RegGpio3ClrR {
        RegGpio3ClrR::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn reg_gpio_3_i(&self) -> RegGpio3IR {
        RegGpio3IR::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bits 30:31"]
    #[inline(always)]
    pub fn reg_gpio_3_mode(&self) -> RegGpio3ModeR {
        RegGpio3ModeR::new(((self.bits >> 30) & 3) as u8)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_3_ie(&mut self) -> RegGpio3IeW<'_, GpioCfg3Spec> {
        RegGpio3IeW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_3_smt(&mut self) -> RegGpio3SmtW<'_, GpioCfg3Spec> {
        RegGpio3SmtW::new(self, 1)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_3_drv(&mut self) -> RegGpio3DrvW<'_, GpioCfg3Spec> {
        RegGpio3DrvW::new(self, 2)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_3_pu(&mut self) -> RegGpio3PuW<'_, GpioCfg3Spec> {
        RegGpio3PuW::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_3_pd(&mut self) -> RegGpio3PdW<'_, GpioCfg3Spec> {
        RegGpio3PdW::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn reg_gpio_3_oe(&mut self) -> RegGpio3OeW<'_, GpioCfg3Spec> {
        RegGpio3OeW::new(self, 6)
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn reg_gpio_3_func_sel(&mut self) -> RegGpio3FuncSelW<'_, GpioCfg3Spec> {
        RegGpio3FuncSelW::new(self, 8)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn reg_gpio_3_int_mode_set(&mut self) -> RegGpio3IntModeSetW<'_, GpioCfg3Spec> {
        RegGpio3IntModeSetW::new(self, 16)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn reg_gpio_3_int_clr(&mut self) -> RegGpio3IntClrW<'_, GpioCfg3Spec> {
        RegGpio3IntClrW::new(self, 20)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn reg_gpio_3_int_mask(&mut self) -> RegGpio3IntMaskW<'_, GpioCfg3Spec> {
        RegGpio3IntMaskW::new(self, 22)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn reg_gpio_3_o(&mut self) -> RegGpio3OW<'_, GpioCfg3Spec> {
        RegGpio3OW::new(self, 24)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn reg_gpio_3_set(&mut self) -> RegGpio3SetW<'_, GpioCfg3Spec> {
        RegGpio3SetW::new(self, 25)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn reg_gpio_3_clr(&mut self) -> RegGpio3ClrW<'_, GpioCfg3Spec> {
        RegGpio3ClrW::new(self, 26)
    }
    #[doc = "Bits 30:31"]
    #[inline(always)]
    pub fn reg_gpio_3_mode(&mut self) -> RegGpio3ModeW<'_, GpioCfg3Spec> {
        RegGpio3ModeW::new(self, 30)
    }
}
#[doc = "gpio_cfg3 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg3::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg3::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpioCfg3Spec;
impl crate::RegisterSpec for GpioCfg3Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpio_cfg3::R`](R) reader structure"]
impl crate::Readable for GpioCfg3Spec {}
#[doc = "`write(|w| ..)` method takes [`gpio_cfg3::W`](W) writer structure"]
impl crate::Writable for GpioCfg3Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpio_cfg3 to value 0x0040_0b02"]
impl crate::Resettable for GpioCfg3Spec {
    const RESET_VALUE: u32 = 0x0040_0b02;
}
