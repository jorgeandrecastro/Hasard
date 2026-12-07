#[doc = "Register `gpio_cfg22` reader"]
pub type R = crate::R<GpioCfg22Spec>;
#[doc = "Register `gpio_cfg22` writer"]
pub type W = crate::W<GpioCfg22Spec>;
#[doc = "Field `reg_gpio_22_ie` reader - "]
pub type RegGpio22IeR = crate::BitReader;
#[doc = "Field `reg_gpio_22_ie` writer - "]
pub type RegGpio22IeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_22_smt` reader - "]
pub type RegGpio22SmtR = crate::BitReader;
#[doc = "Field `reg_gpio_22_smt` writer - "]
pub type RegGpio22SmtW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_22_drv` reader - "]
pub type RegGpio22DrvR = crate::FieldReader;
#[doc = "Field `reg_gpio_22_drv` writer - "]
pub type RegGpio22DrvW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `reg_gpio_22_pu` reader - "]
pub type RegGpio22PuR = crate::BitReader;
#[doc = "Field `reg_gpio_22_pu` writer - "]
pub type RegGpio22PuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_22_pd` reader - "]
pub type RegGpio22PdR = crate::BitReader;
#[doc = "Field `reg_gpio_22_pd` writer - "]
pub type RegGpio22PdW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_22_oe` reader - "]
pub type RegGpio22OeR = crate::BitReader;
#[doc = "Field `reg_gpio_22_oe` writer - "]
pub type RegGpio22OeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_22_func_sel` reader - "]
pub type RegGpio22FuncSelR = crate::FieldReader;
#[doc = "Field `reg_gpio_22_func_sel` writer - "]
pub type RegGpio22FuncSelW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Field `reg_gpio_22_int_mode_set` reader - "]
pub type RegGpio22IntModeSetR = crate::FieldReader;
#[doc = "Field `reg_gpio_22_int_mode_set` writer - "]
pub type RegGpio22IntModeSetW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `reg_gpio_22_int_clr` reader - "]
pub type RegGpio22IntClrR = crate::BitReader;
#[doc = "Field `reg_gpio_22_int_clr` writer - "]
pub type RegGpio22IntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `gpio_22_int_stat` reader - "]
pub type Gpio22IntStatR = crate::BitReader;
#[doc = "Field `reg_gpio_22_int_mask` reader - "]
pub type RegGpio22IntMaskR = crate::BitReader;
#[doc = "Field `reg_gpio_22_int_mask` writer - "]
pub type RegGpio22IntMaskW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_22_o` reader - "]
pub type RegGpio22OR = crate::BitReader;
#[doc = "Field `reg_gpio_22_o` writer - "]
pub type RegGpio22OW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_22_set` reader - "]
pub type RegGpio22SetR = crate::BitReader;
#[doc = "Field `reg_gpio_22_set` writer - "]
pub type RegGpio22SetW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_22_clr` reader - "]
pub type RegGpio22ClrR = crate::BitReader;
#[doc = "Field `reg_gpio_22_clr` writer - "]
pub type RegGpio22ClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_22_i` reader - "]
pub type RegGpio22IR = crate::BitReader;
#[doc = "Field `reg_gpio_22_mode` reader - "]
pub type RegGpio22ModeR = crate::FieldReader;
#[doc = "Field `reg_gpio_22_mode` writer - "]
pub type RegGpio22ModeW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_22_ie(&self) -> RegGpio22IeR {
        RegGpio22IeR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_22_smt(&self) -> RegGpio22SmtR {
        RegGpio22SmtR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_22_drv(&self) -> RegGpio22DrvR {
        RegGpio22DrvR::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_22_pu(&self) -> RegGpio22PuR {
        RegGpio22PuR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_22_pd(&self) -> RegGpio22PdR {
        RegGpio22PdR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn reg_gpio_22_oe(&self) -> RegGpio22OeR {
        RegGpio22OeR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn reg_gpio_22_func_sel(&self) -> RegGpio22FuncSelR {
        RegGpio22FuncSelR::new(((self.bits >> 8) & 0x1f) as u8)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn reg_gpio_22_int_mode_set(&self) -> RegGpio22IntModeSetR {
        RegGpio22IntModeSetR::new(((self.bits >> 16) & 0x0f) as u8)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn reg_gpio_22_int_clr(&self) -> RegGpio22IntClrR {
        RegGpio22IntClrR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn gpio_22_int_stat(&self) -> Gpio22IntStatR {
        Gpio22IntStatR::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn reg_gpio_22_int_mask(&self) -> RegGpio22IntMaskR {
        RegGpio22IntMaskR::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn reg_gpio_22_o(&self) -> RegGpio22OR {
        RegGpio22OR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn reg_gpio_22_set(&self) -> RegGpio22SetR {
        RegGpio22SetR::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn reg_gpio_22_clr(&self) -> RegGpio22ClrR {
        RegGpio22ClrR::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn reg_gpio_22_i(&self) -> RegGpio22IR {
        RegGpio22IR::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bits 30:31"]
    #[inline(always)]
    pub fn reg_gpio_22_mode(&self) -> RegGpio22ModeR {
        RegGpio22ModeR::new(((self.bits >> 30) & 3) as u8)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_22_ie(&mut self) -> RegGpio22IeW<'_, GpioCfg22Spec> {
        RegGpio22IeW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_22_smt(&mut self) -> RegGpio22SmtW<'_, GpioCfg22Spec> {
        RegGpio22SmtW::new(self, 1)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_22_drv(&mut self) -> RegGpio22DrvW<'_, GpioCfg22Spec> {
        RegGpio22DrvW::new(self, 2)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_22_pu(&mut self) -> RegGpio22PuW<'_, GpioCfg22Spec> {
        RegGpio22PuW::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_22_pd(&mut self) -> RegGpio22PdW<'_, GpioCfg22Spec> {
        RegGpio22PdW::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn reg_gpio_22_oe(&mut self) -> RegGpio22OeW<'_, GpioCfg22Spec> {
        RegGpio22OeW::new(self, 6)
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn reg_gpio_22_func_sel(&mut self) -> RegGpio22FuncSelW<'_, GpioCfg22Spec> {
        RegGpio22FuncSelW::new(self, 8)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn reg_gpio_22_int_mode_set(&mut self) -> RegGpio22IntModeSetW<'_, GpioCfg22Spec> {
        RegGpio22IntModeSetW::new(self, 16)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn reg_gpio_22_int_clr(&mut self) -> RegGpio22IntClrW<'_, GpioCfg22Spec> {
        RegGpio22IntClrW::new(self, 20)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn reg_gpio_22_int_mask(&mut self) -> RegGpio22IntMaskW<'_, GpioCfg22Spec> {
        RegGpio22IntMaskW::new(self, 22)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn reg_gpio_22_o(&mut self) -> RegGpio22OW<'_, GpioCfg22Spec> {
        RegGpio22OW::new(self, 24)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn reg_gpio_22_set(&mut self) -> RegGpio22SetW<'_, GpioCfg22Spec> {
        RegGpio22SetW::new(self, 25)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn reg_gpio_22_clr(&mut self) -> RegGpio22ClrW<'_, GpioCfg22Spec> {
        RegGpio22ClrW::new(self, 26)
    }
    #[doc = "Bits 30:31"]
    #[inline(always)]
    pub fn reg_gpio_22_mode(&mut self) -> RegGpio22ModeW<'_, GpioCfg22Spec> {
        RegGpio22ModeW::new(self, 30)
    }
}
#[doc = "gpio_cfg22 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg22::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg22::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpioCfg22Spec;
impl crate::RegisterSpec for GpioCfg22Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpio_cfg22::R`](R) reader structure"]
impl crate::Readable for GpioCfg22Spec {}
#[doc = "`write(|w| ..)` method takes [`gpio_cfg22::W`](W) writer structure"]
impl crate::Writable for GpioCfg22Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpio_cfg22 to value 0x0040_0b02"]
impl crate::Resettable for GpioCfg22Spec {
    const RESET_VALUE: u32 = 0x0040_0b02;
}
