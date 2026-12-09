#[doc = "Register `gpio_cfg28` reader"]
pub type R = crate::R<GpioCfg28Spec>;
#[doc = "Register `gpio_cfg28` writer"]
pub type W = crate::W<GpioCfg28Spec>;
#[doc = "Field `reg_gpio_28_ie` reader - "]
pub type RegGpio28IeR = crate::BitReader;
#[doc = "Field `reg_gpio_28_ie` writer - "]
pub type RegGpio28IeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_28_smt` reader - "]
pub type RegGpio28SmtR = crate::BitReader;
#[doc = "Field `reg_gpio_28_smt` writer - "]
pub type RegGpio28SmtW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_28_drv` reader - "]
pub type RegGpio28DrvR = crate::FieldReader;
#[doc = "Field `reg_gpio_28_drv` writer - "]
pub type RegGpio28DrvW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `reg_gpio_28_pu` reader - "]
pub type RegGpio28PuR = crate::BitReader;
#[doc = "Field `reg_gpio_28_pu` writer - "]
pub type RegGpio28PuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_28_pd` reader - "]
pub type RegGpio28PdR = crate::BitReader;
#[doc = "Field `reg_gpio_28_pd` writer - "]
pub type RegGpio28PdW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_28_oe` reader - "]
pub type RegGpio28OeR = crate::BitReader;
#[doc = "Field `reg_gpio_28_oe` writer - "]
pub type RegGpio28OeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_28_func_sel` reader - "]
pub type RegGpio28FuncSelR = crate::FieldReader;
#[doc = "Field `reg_gpio_28_func_sel` writer - "]
pub type RegGpio28FuncSelW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Field `reg_gpio_28_int_mode_set` reader - "]
pub type RegGpio28IntModeSetR = crate::FieldReader;
#[doc = "Field `reg_gpio_28_int_mode_set` writer - "]
pub type RegGpio28IntModeSetW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `reg_gpio_28_int_clr` reader - "]
pub type RegGpio28IntClrR = crate::BitReader;
#[doc = "Field `reg_gpio_28_int_clr` writer - "]
pub type RegGpio28IntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `gpio_28_int_stat` reader - "]
pub type Gpio28IntStatR = crate::BitReader;
#[doc = "Field `reg_gpio_28_int_mask` reader - "]
pub type RegGpio28IntMaskR = crate::BitReader;
#[doc = "Field `reg_gpio_28_int_mask` writer - "]
pub type RegGpio28IntMaskW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_28_o` reader - "]
pub type RegGpio28OR = crate::BitReader;
#[doc = "Field `reg_gpio_28_o` writer - "]
pub type RegGpio28OW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_28_set` reader - "]
pub type RegGpio28SetR = crate::BitReader;
#[doc = "Field `reg_gpio_28_set` writer - "]
pub type RegGpio28SetW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_28_clr` reader - "]
pub type RegGpio28ClrR = crate::BitReader;
#[doc = "Field `reg_gpio_28_clr` writer - "]
pub type RegGpio28ClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_28_i` reader - "]
pub type RegGpio28IR = crate::BitReader;
#[doc = "Field `reg_gpio_28_mode` reader - "]
pub type RegGpio28ModeR = crate::FieldReader;
#[doc = "Field `reg_gpio_28_mode` writer - "]
pub type RegGpio28ModeW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_28_ie(&self) -> RegGpio28IeR {
        RegGpio28IeR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_28_smt(&self) -> RegGpio28SmtR {
        RegGpio28SmtR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_28_drv(&self) -> RegGpio28DrvR {
        RegGpio28DrvR::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_28_pu(&self) -> RegGpio28PuR {
        RegGpio28PuR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_28_pd(&self) -> RegGpio28PdR {
        RegGpio28PdR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn reg_gpio_28_oe(&self) -> RegGpio28OeR {
        RegGpio28OeR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn reg_gpio_28_func_sel(&self) -> RegGpio28FuncSelR {
        RegGpio28FuncSelR::new(((self.bits >> 8) & 0x1f) as u8)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn reg_gpio_28_int_mode_set(&self) -> RegGpio28IntModeSetR {
        RegGpio28IntModeSetR::new(((self.bits >> 16) & 0x0f) as u8)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn reg_gpio_28_int_clr(&self) -> RegGpio28IntClrR {
        RegGpio28IntClrR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn gpio_28_int_stat(&self) -> Gpio28IntStatR {
        Gpio28IntStatR::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn reg_gpio_28_int_mask(&self) -> RegGpio28IntMaskR {
        RegGpio28IntMaskR::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn reg_gpio_28_o(&self) -> RegGpio28OR {
        RegGpio28OR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn reg_gpio_28_set(&self) -> RegGpio28SetR {
        RegGpio28SetR::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn reg_gpio_28_clr(&self) -> RegGpio28ClrR {
        RegGpio28ClrR::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn reg_gpio_28_i(&self) -> RegGpio28IR {
        RegGpio28IR::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bits 30:31"]
    #[inline(always)]
    pub fn reg_gpio_28_mode(&self) -> RegGpio28ModeR {
        RegGpio28ModeR::new(((self.bits >> 30) & 3) as u8)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_28_ie(&mut self) -> RegGpio28IeW<'_, GpioCfg28Spec> {
        RegGpio28IeW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_28_smt(&mut self) -> RegGpio28SmtW<'_, GpioCfg28Spec> {
        RegGpio28SmtW::new(self, 1)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_28_drv(&mut self) -> RegGpio28DrvW<'_, GpioCfg28Spec> {
        RegGpio28DrvW::new(self, 2)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_28_pu(&mut self) -> RegGpio28PuW<'_, GpioCfg28Spec> {
        RegGpio28PuW::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_28_pd(&mut self) -> RegGpio28PdW<'_, GpioCfg28Spec> {
        RegGpio28PdW::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn reg_gpio_28_oe(&mut self) -> RegGpio28OeW<'_, GpioCfg28Spec> {
        RegGpio28OeW::new(self, 6)
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn reg_gpio_28_func_sel(&mut self) -> RegGpio28FuncSelW<'_, GpioCfg28Spec> {
        RegGpio28FuncSelW::new(self, 8)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn reg_gpio_28_int_mode_set(&mut self) -> RegGpio28IntModeSetW<'_, GpioCfg28Spec> {
        RegGpio28IntModeSetW::new(self, 16)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn reg_gpio_28_int_clr(&mut self) -> RegGpio28IntClrW<'_, GpioCfg28Spec> {
        RegGpio28IntClrW::new(self, 20)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn reg_gpio_28_int_mask(&mut self) -> RegGpio28IntMaskW<'_, GpioCfg28Spec> {
        RegGpio28IntMaskW::new(self, 22)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn reg_gpio_28_o(&mut self) -> RegGpio28OW<'_, GpioCfg28Spec> {
        RegGpio28OW::new(self, 24)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn reg_gpio_28_set(&mut self) -> RegGpio28SetW<'_, GpioCfg28Spec> {
        RegGpio28SetW::new(self, 25)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn reg_gpio_28_clr(&mut self) -> RegGpio28ClrW<'_, GpioCfg28Spec> {
        RegGpio28ClrW::new(self, 26)
    }
    #[doc = "Bits 30:31"]
    #[inline(always)]
    pub fn reg_gpio_28_mode(&mut self) -> RegGpio28ModeW<'_, GpioCfg28Spec> {
        RegGpio28ModeW::new(self, 30)
    }
}
#[doc = "gpio_cfg28 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg28::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg28::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpioCfg28Spec;
impl crate::RegisterSpec for GpioCfg28Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpio_cfg28::R`](R) reader structure"]
impl crate::Readable for GpioCfg28Spec {}
#[doc = "`write(|w| ..)` method takes [`gpio_cfg28::W`](W) writer structure"]
impl crate::Writable for GpioCfg28Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpio_cfg28 to value 0x0040_0b02"]
impl crate::Resettable for GpioCfg28Spec {
    const RESET_VALUE: u32 = 0x0040_0b02;
}
