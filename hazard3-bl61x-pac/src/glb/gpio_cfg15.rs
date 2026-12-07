#[doc = "Register `gpio_cfg15` reader"]
pub type R = crate::R<GpioCfg15Spec>;
#[doc = "Register `gpio_cfg15` writer"]
pub type W = crate::W<GpioCfg15Spec>;
#[doc = "Field `reg_gpio_15_ie` reader - "]
pub type RegGpio15IeR = crate::BitReader;
#[doc = "Field `reg_gpio_15_ie` writer - "]
pub type RegGpio15IeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_15_smt` reader - "]
pub type RegGpio15SmtR = crate::BitReader;
#[doc = "Field `reg_gpio_15_smt` writer - "]
pub type RegGpio15SmtW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_15_drv` reader - "]
pub type RegGpio15DrvR = crate::FieldReader;
#[doc = "Field `reg_gpio_15_drv` writer - "]
pub type RegGpio15DrvW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `reg_gpio_15_pu` reader - "]
pub type RegGpio15PuR = crate::BitReader;
#[doc = "Field `reg_gpio_15_pu` writer - "]
pub type RegGpio15PuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_15_pd` reader - "]
pub type RegGpio15PdR = crate::BitReader;
#[doc = "Field `reg_gpio_15_pd` writer - "]
pub type RegGpio15PdW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_15_oe` reader - "]
pub type RegGpio15OeR = crate::BitReader;
#[doc = "Field `reg_gpio_15_oe` writer - "]
pub type RegGpio15OeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_15_func_sel` reader - "]
pub type RegGpio15FuncSelR = crate::FieldReader;
#[doc = "Field `reg_gpio_15_func_sel` writer - "]
pub type RegGpio15FuncSelW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Field `reg_gpio_15_int_mode_set` reader - "]
pub type RegGpio15IntModeSetR = crate::FieldReader;
#[doc = "Field `reg_gpio_15_int_mode_set` writer - "]
pub type RegGpio15IntModeSetW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `reg_gpio_15_int_clr` reader - "]
pub type RegGpio15IntClrR = crate::BitReader;
#[doc = "Field `reg_gpio_15_int_clr` writer - "]
pub type RegGpio15IntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `gpio_15_int_stat` reader - "]
pub type Gpio15IntStatR = crate::BitReader;
#[doc = "Field `reg_gpio_15_int_mask` reader - "]
pub type RegGpio15IntMaskR = crate::BitReader;
#[doc = "Field `reg_gpio_15_int_mask` writer - "]
pub type RegGpio15IntMaskW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_15_o` reader - "]
pub type RegGpio15OR = crate::BitReader;
#[doc = "Field `reg_gpio_15_o` writer - "]
pub type RegGpio15OW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_15_set` reader - "]
pub type RegGpio15SetR = crate::BitReader;
#[doc = "Field `reg_gpio_15_set` writer - "]
pub type RegGpio15SetW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_15_clr` reader - "]
pub type RegGpio15ClrR = crate::BitReader;
#[doc = "Field `reg_gpio_15_clr` writer - "]
pub type RegGpio15ClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_15_i` reader - "]
pub type RegGpio15IR = crate::BitReader;
#[doc = "Field `reg_gpio_15_mode` reader - "]
pub type RegGpio15ModeR = crate::FieldReader;
#[doc = "Field `reg_gpio_15_mode` writer - "]
pub type RegGpio15ModeW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_15_ie(&self) -> RegGpio15IeR {
        RegGpio15IeR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_15_smt(&self) -> RegGpio15SmtR {
        RegGpio15SmtR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_15_drv(&self) -> RegGpio15DrvR {
        RegGpio15DrvR::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_15_pu(&self) -> RegGpio15PuR {
        RegGpio15PuR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_15_pd(&self) -> RegGpio15PdR {
        RegGpio15PdR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn reg_gpio_15_oe(&self) -> RegGpio15OeR {
        RegGpio15OeR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn reg_gpio_15_func_sel(&self) -> RegGpio15FuncSelR {
        RegGpio15FuncSelR::new(((self.bits >> 8) & 0x1f) as u8)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn reg_gpio_15_int_mode_set(&self) -> RegGpio15IntModeSetR {
        RegGpio15IntModeSetR::new(((self.bits >> 16) & 0x0f) as u8)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn reg_gpio_15_int_clr(&self) -> RegGpio15IntClrR {
        RegGpio15IntClrR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn gpio_15_int_stat(&self) -> Gpio15IntStatR {
        Gpio15IntStatR::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn reg_gpio_15_int_mask(&self) -> RegGpio15IntMaskR {
        RegGpio15IntMaskR::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn reg_gpio_15_o(&self) -> RegGpio15OR {
        RegGpio15OR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn reg_gpio_15_set(&self) -> RegGpio15SetR {
        RegGpio15SetR::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn reg_gpio_15_clr(&self) -> RegGpio15ClrR {
        RegGpio15ClrR::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn reg_gpio_15_i(&self) -> RegGpio15IR {
        RegGpio15IR::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bits 30:31"]
    #[inline(always)]
    pub fn reg_gpio_15_mode(&self) -> RegGpio15ModeR {
        RegGpio15ModeR::new(((self.bits >> 30) & 3) as u8)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_15_ie(&mut self) -> RegGpio15IeW<'_, GpioCfg15Spec> {
        RegGpio15IeW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_15_smt(&mut self) -> RegGpio15SmtW<'_, GpioCfg15Spec> {
        RegGpio15SmtW::new(self, 1)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_15_drv(&mut self) -> RegGpio15DrvW<'_, GpioCfg15Spec> {
        RegGpio15DrvW::new(self, 2)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_15_pu(&mut self) -> RegGpio15PuW<'_, GpioCfg15Spec> {
        RegGpio15PuW::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_15_pd(&mut self) -> RegGpio15PdW<'_, GpioCfg15Spec> {
        RegGpio15PdW::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn reg_gpio_15_oe(&mut self) -> RegGpio15OeW<'_, GpioCfg15Spec> {
        RegGpio15OeW::new(self, 6)
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn reg_gpio_15_func_sel(&mut self) -> RegGpio15FuncSelW<'_, GpioCfg15Spec> {
        RegGpio15FuncSelW::new(self, 8)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn reg_gpio_15_int_mode_set(&mut self) -> RegGpio15IntModeSetW<'_, GpioCfg15Spec> {
        RegGpio15IntModeSetW::new(self, 16)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn reg_gpio_15_int_clr(&mut self) -> RegGpio15IntClrW<'_, GpioCfg15Spec> {
        RegGpio15IntClrW::new(self, 20)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn reg_gpio_15_int_mask(&mut self) -> RegGpio15IntMaskW<'_, GpioCfg15Spec> {
        RegGpio15IntMaskW::new(self, 22)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn reg_gpio_15_o(&mut self) -> RegGpio15OW<'_, GpioCfg15Spec> {
        RegGpio15OW::new(self, 24)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn reg_gpio_15_set(&mut self) -> RegGpio15SetW<'_, GpioCfg15Spec> {
        RegGpio15SetW::new(self, 25)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn reg_gpio_15_clr(&mut self) -> RegGpio15ClrW<'_, GpioCfg15Spec> {
        RegGpio15ClrW::new(self, 26)
    }
    #[doc = "Bits 30:31"]
    #[inline(always)]
    pub fn reg_gpio_15_mode(&mut self) -> RegGpio15ModeW<'_, GpioCfg15Spec> {
        RegGpio15ModeW::new(self, 30)
    }
}
#[doc = "gpio_cfg15 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg15::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg15::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpioCfg15Spec;
impl crate::RegisterSpec for GpioCfg15Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpio_cfg15::R`](R) reader structure"]
impl crate::Readable for GpioCfg15Spec {}
#[doc = "`write(|w| ..)` method takes [`gpio_cfg15::W`](W) writer structure"]
impl crate::Writable for GpioCfg15Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpio_cfg15 to value 0x0040_0b02"]
impl crate::Resettable for GpioCfg15Spec {
    const RESET_VALUE: u32 = 0x0040_0b02;
}
