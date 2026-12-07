#[doc = "Register `gpio_cfg20` reader"]
pub type R = crate::R<GpioCfg20Spec>;
#[doc = "Register `gpio_cfg20` writer"]
pub type W = crate::W<GpioCfg20Spec>;
#[doc = "Field `reg_gpio_20_ie` reader - "]
pub type RegGpio20IeR = crate::BitReader;
#[doc = "Field `reg_gpio_20_ie` writer - "]
pub type RegGpio20IeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_20_smt` reader - "]
pub type RegGpio20SmtR = crate::BitReader;
#[doc = "Field `reg_gpio_20_smt` writer - "]
pub type RegGpio20SmtW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_20_drv` reader - "]
pub type RegGpio20DrvR = crate::FieldReader;
#[doc = "Field `reg_gpio_20_drv` writer - "]
pub type RegGpio20DrvW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `reg_gpio_20_pu` reader - "]
pub type RegGpio20PuR = crate::BitReader;
#[doc = "Field `reg_gpio_20_pu` writer - "]
pub type RegGpio20PuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_20_pd` reader - "]
pub type RegGpio20PdR = crate::BitReader;
#[doc = "Field `reg_gpio_20_pd` writer - "]
pub type RegGpio20PdW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_20_oe` reader - "]
pub type RegGpio20OeR = crate::BitReader;
#[doc = "Field `reg_gpio_20_oe` writer - "]
pub type RegGpio20OeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_20_func_sel` reader - "]
pub type RegGpio20FuncSelR = crate::FieldReader;
#[doc = "Field `reg_gpio_20_func_sel` writer - "]
pub type RegGpio20FuncSelW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Field `reg_gpio_20_int_mode_set` reader - "]
pub type RegGpio20IntModeSetR = crate::FieldReader;
#[doc = "Field `reg_gpio_20_int_mode_set` writer - "]
pub type RegGpio20IntModeSetW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `reg_gpio_20_int_clr` reader - "]
pub type RegGpio20IntClrR = crate::BitReader;
#[doc = "Field `reg_gpio_20_int_clr` writer - "]
pub type RegGpio20IntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `gpio_20_int_stat` reader - "]
pub type Gpio20IntStatR = crate::BitReader;
#[doc = "Field `reg_gpio_20_int_mask` reader - "]
pub type RegGpio20IntMaskR = crate::BitReader;
#[doc = "Field `reg_gpio_20_int_mask` writer - "]
pub type RegGpio20IntMaskW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_20_o` reader - "]
pub type RegGpio20OR = crate::BitReader;
#[doc = "Field `reg_gpio_20_o` writer - "]
pub type RegGpio20OW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_20_set` reader - "]
pub type RegGpio20SetR = crate::BitReader;
#[doc = "Field `reg_gpio_20_set` writer - "]
pub type RegGpio20SetW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_20_clr` reader - "]
pub type RegGpio20ClrR = crate::BitReader;
#[doc = "Field `reg_gpio_20_clr` writer - "]
pub type RegGpio20ClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_20_i` reader - "]
pub type RegGpio20IR = crate::BitReader;
#[doc = "Field `reg_gpio_20_mode` reader - "]
pub type RegGpio20ModeR = crate::FieldReader;
#[doc = "Field `reg_gpio_20_mode` writer - "]
pub type RegGpio20ModeW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_20_ie(&self) -> RegGpio20IeR {
        RegGpio20IeR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_20_smt(&self) -> RegGpio20SmtR {
        RegGpio20SmtR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_20_drv(&self) -> RegGpio20DrvR {
        RegGpio20DrvR::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_20_pu(&self) -> RegGpio20PuR {
        RegGpio20PuR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_20_pd(&self) -> RegGpio20PdR {
        RegGpio20PdR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn reg_gpio_20_oe(&self) -> RegGpio20OeR {
        RegGpio20OeR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn reg_gpio_20_func_sel(&self) -> RegGpio20FuncSelR {
        RegGpio20FuncSelR::new(((self.bits >> 8) & 0x1f) as u8)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn reg_gpio_20_int_mode_set(&self) -> RegGpio20IntModeSetR {
        RegGpio20IntModeSetR::new(((self.bits >> 16) & 0x0f) as u8)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn reg_gpio_20_int_clr(&self) -> RegGpio20IntClrR {
        RegGpio20IntClrR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn gpio_20_int_stat(&self) -> Gpio20IntStatR {
        Gpio20IntStatR::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn reg_gpio_20_int_mask(&self) -> RegGpio20IntMaskR {
        RegGpio20IntMaskR::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn reg_gpio_20_o(&self) -> RegGpio20OR {
        RegGpio20OR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn reg_gpio_20_set(&self) -> RegGpio20SetR {
        RegGpio20SetR::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn reg_gpio_20_clr(&self) -> RegGpio20ClrR {
        RegGpio20ClrR::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn reg_gpio_20_i(&self) -> RegGpio20IR {
        RegGpio20IR::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bits 30:31"]
    #[inline(always)]
    pub fn reg_gpio_20_mode(&self) -> RegGpio20ModeR {
        RegGpio20ModeR::new(((self.bits >> 30) & 3) as u8)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_20_ie(&mut self) -> RegGpio20IeW<'_, GpioCfg20Spec> {
        RegGpio20IeW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_20_smt(&mut self) -> RegGpio20SmtW<'_, GpioCfg20Spec> {
        RegGpio20SmtW::new(self, 1)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_20_drv(&mut self) -> RegGpio20DrvW<'_, GpioCfg20Spec> {
        RegGpio20DrvW::new(self, 2)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_20_pu(&mut self) -> RegGpio20PuW<'_, GpioCfg20Spec> {
        RegGpio20PuW::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_20_pd(&mut self) -> RegGpio20PdW<'_, GpioCfg20Spec> {
        RegGpio20PdW::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn reg_gpio_20_oe(&mut self) -> RegGpio20OeW<'_, GpioCfg20Spec> {
        RegGpio20OeW::new(self, 6)
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn reg_gpio_20_func_sel(&mut self) -> RegGpio20FuncSelW<'_, GpioCfg20Spec> {
        RegGpio20FuncSelW::new(self, 8)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn reg_gpio_20_int_mode_set(&mut self) -> RegGpio20IntModeSetW<'_, GpioCfg20Spec> {
        RegGpio20IntModeSetW::new(self, 16)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn reg_gpio_20_int_clr(&mut self) -> RegGpio20IntClrW<'_, GpioCfg20Spec> {
        RegGpio20IntClrW::new(self, 20)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn reg_gpio_20_int_mask(&mut self) -> RegGpio20IntMaskW<'_, GpioCfg20Spec> {
        RegGpio20IntMaskW::new(self, 22)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn reg_gpio_20_o(&mut self) -> RegGpio20OW<'_, GpioCfg20Spec> {
        RegGpio20OW::new(self, 24)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn reg_gpio_20_set(&mut self) -> RegGpio20SetW<'_, GpioCfg20Spec> {
        RegGpio20SetW::new(self, 25)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn reg_gpio_20_clr(&mut self) -> RegGpio20ClrW<'_, GpioCfg20Spec> {
        RegGpio20ClrW::new(self, 26)
    }
    #[doc = "Bits 30:31"]
    #[inline(always)]
    pub fn reg_gpio_20_mode(&mut self) -> RegGpio20ModeW<'_, GpioCfg20Spec> {
        RegGpio20ModeW::new(self, 30)
    }
}
#[doc = "gpio_cfg20 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg20::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg20::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpioCfg20Spec;
impl crate::RegisterSpec for GpioCfg20Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpio_cfg20::R`](R) reader structure"]
impl crate::Readable for GpioCfg20Spec {}
#[doc = "`write(|w| ..)` method takes [`gpio_cfg20::W`](W) writer structure"]
impl crate::Writable for GpioCfg20Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpio_cfg20 to value 0x0040_0b02"]
impl crate::Resettable for GpioCfg20Spec {
    const RESET_VALUE: u32 = 0x0040_0b02;
}
