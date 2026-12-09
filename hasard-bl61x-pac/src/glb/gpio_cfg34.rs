#[doc = "Register `gpio_cfg34` reader"]
pub type R = crate::R<GpioCfg34Spec>;
#[doc = "Register `gpio_cfg34` writer"]
pub type W = crate::W<GpioCfg34Spec>;
#[doc = "Field `reg_gpio_34_ie` reader - "]
pub type RegGpio34IeR = crate::BitReader;
#[doc = "Field `reg_gpio_34_ie` writer - "]
pub type RegGpio34IeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_34_smt` reader - "]
pub type RegGpio34SmtR = crate::BitReader;
#[doc = "Field `reg_gpio_34_smt` writer - "]
pub type RegGpio34SmtW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_34_drv` reader - "]
pub type RegGpio34DrvR = crate::FieldReader;
#[doc = "Field `reg_gpio_34_drv` writer - "]
pub type RegGpio34DrvW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `reg_gpio_34_pu` reader - "]
pub type RegGpio34PuR = crate::BitReader;
#[doc = "Field `reg_gpio_34_pu` writer - "]
pub type RegGpio34PuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_34_pd` reader - "]
pub type RegGpio34PdR = crate::BitReader;
#[doc = "Field `reg_gpio_34_pd` writer - "]
pub type RegGpio34PdW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_34_oe` reader - "]
pub type RegGpio34OeR = crate::BitReader;
#[doc = "Field `reg_gpio_34_oe` writer - "]
pub type RegGpio34OeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_34_func_sel` reader - "]
pub type RegGpio34FuncSelR = crate::FieldReader;
#[doc = "Field `reg_gpio_34_func_sel` writer - "]
pub type RegGpio34FuncSelW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Field `reg_gpio_34_int_mode_set` reader - "]
pub type RegGpio34IntModeSetR = crate::FieldReader;
#[doc = "Field `reg_gpio_34_int_mode_set` writer - "]
pub type RegGpio34IntModeSetW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `reg_gpio_34_int_clr` reader - "]
pub type RegGpio34IntClrR = crate::BitReader;
#[doc = "Field `reg_gpio_34_int_clr` writer - "]
pub type RegGpio34IntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `gpio_34_int_stat` reader - "]
pub type Gpio34IntStatR = crate::BitReader;
#[doc = "Field `reg_gpio_34_int_mask` reader - "]
pub type RegGpio34IntMaskR = crate::BitReader;
#[doc = "Field `reg_gpio_34_int_mask` writer - "]
pub type RegGpio34IntMaskW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_34_o` reader - "]
pub type RegGpio34OR = crate::BitReader;
#[doc = "Field `reg_gpio_34_o` writer - "]
pub type RegGpio34OW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_34_set` reader - "]
pub type RegGpio34SetR = crate::BitReader;
#[doc = "Field `reg_gpio_34_set` writer - "]
pub type RegGpio34SetW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_34_clr` reader - "]
pub type RegGpio34ClrR = crate::BitReader;
#[doc = "Field `reg_gpio_34_clr` writer - "]
pub type RegGpio34ClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_34_i` reader - "]
pub type RegGpio34IR = crate::BitReader;
#[doc = "Field `reg_gpio_34_mode` reader - "]
pub type RegGpio34ModeR = crate::FieldReader;
#[doc = "Field `reg_gpio_34_mode` writer - "]
pub type RegGpio34ModeW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_34_ie(&self) -> RegGpio34IeR {
        RegGpio34IeR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_34_smt(&self) -> RegGpio34SmtR {
        RegGpio34SmtR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_34_drv(&self) -> RegGpio34DrvR {
        RegGpio34DrvR::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_34_pu(&self) -> RegGpio34PuR {
        RegGpio34PuR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_34_pd(&self) -> RegGpio34PdR {
        RegGpio34PdR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn reg_gpio_34_oe(&self) -> RegGpio34OeR {
        RegGpio34OeR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn reg_gpio_34_func_sel(&self) -> RegGpio34FuncSelR {
        RegGpio34FuncSelR::new(((self.bits >> 8) & 0x1f) as u8)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn reg_gpio_34_int_mode_set(&self) -> RegGpio34IntModeSetR {
        RegGpio34IntModeSetR::new(((self.bits >> 16) & 0x0f) as u8)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn reg_gpio_34_int_clr(&self) -> RegGpio34IntClrR {
        RegGpio34IntClrR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn gpio_34_int_stat(&self) -> Gpio34IntStatR {
        Gpio34IntStatR::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn reg_gpio_34_int_mask(&self) -> RegGpio34IntMaskR {
        RegGpio34IntMaskR::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn reg_gpio_34_o(&self) -> RegGpio34OR {
        RegGpio34OR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn reg_gpio_34_set(&self) -> RegGpio34SetR {
        RegGpio34SetR::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn reg_gpio_34_clr(&self) -> RegGpio34ClrR {
        RegGpio34ClrR::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn reg_gpio_34_i(&self) -> RegGpio34IR {
        RegGpio34IR::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bits 30:31"]
    #[inline(always)]
    pub fn reg_gpio_34_mode(&self) -> RegGpio34ModeR {
        RegGpio34ModeR::new(((self.bits >> 30) & 3) as u8)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_34_ie(&mut self) -> RegGpio34IeW<'_, GpioCfg34Spec> {
        RegGpio34IeW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_34_smt(&mut self) -> RegGpio34SmtW<'_, GpioCfg34Spec> {
        RegGpio34SmtW::new(self, 1)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_34_drv(&mut self) -> RegGpio34DrvW<'_, GpioCfg34Spec> {
        RegGpio34DrvW::new(self, 2)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_34_pu(&mut self) -> RegGpio34PuW<'_, GpioCfg34Spec> {
        RegGpio34PuW::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_34_pd(&mut self) -> RegGpio34PdW<'_, GpioCfg34Spec> {
        RegGpio34PdW::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn reg_gpio_34_oe(&mut self) -> RegGpio34OeW<'_, GpioCfg34Spec> {
        RegGpio34OeW::new(self, 6)
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn reg_gpio_34_func_sel(&mut self) -> RegGpio34FuncSelW<'_, GpioCfg34Spec> {
        RegGpio34FuncSelW::new(self, 8)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn reg_gpio_34_int_mode_set(&mut self) -> RegGpio34IntModeSetW<'_, GpioCfg34Spec> {
        RegGpio34IntModeSetW::new(self, 16)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn reg_gpio_34_int_clr(&mut self) -> RegGpio34IntClrW<'_, GpioCfg34Spec> {
        RegGpio34IntClrW::new(self, 20)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn reg_gpio_34_int_mask(&mut self) -> RegGpio34IntMaskW<'_, GpioCfg34Spec> {
        RegGpio34IntMaskW::new(self, 22)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn reg_gpio_34_o(&mut self) -> RegGpio34OW<'_, GpioCfg34Spec> {
        RegGpio34OW::new(self, 24)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn reg_gpio_34_set(&mut self) -> RegGpio34SetW<'_, GpioCfg34Spec> {
        RegGpio34SetW::new(self, 25)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn reg_gpio_34_clr(&mut self) -> RegGpio34ClrW<'_, GpioCfg34Spec> {
        RegGpio34ClrW::new(self, 26)
    }
    #[doc = "Bits 30:31"]
    #[inline(always)]
    pub fn reg_gpio_34_mode(&mut self) -> RegGpio34ModeW<'_, GpioCfg34Spec> {
        RegGpio34ModeW::new(self, 30)
    }
}
#[doc = "gpio_cfg34 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg34::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg34::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpioCfg34Spec;
impl crate::RegisterSpec for GpioCfg34Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpio_cfg34::R`](R) reader structure"]
impl crate::Readable for GpioCfg34Spec {}
#[doc = "`write(|w| ..)` method takes [`gpio_cfg34::W`](W) writer structure"]
impl crate::Writable for GpioCfg34Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpio_cfg34 to value 0x0040_0b02"]
impl crate::Resettable for GpioCfg34Spec {
    const RESET_VALUE: u32 = 0x0040_0b02;
}
