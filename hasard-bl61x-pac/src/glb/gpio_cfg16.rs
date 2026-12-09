#[doc = "Register `gpio_cfg16` reader"]
pub type R = crate::R<GpioCfg16Spec>;
#[doc = "Register `gpio_cfg16` writer"]
pub type W = crate::W<GpioCfg16Spec>;
#[doc = "Field `reg_gpio_16_ie` reader - "]
pub type RegGpio16IeR = crate::BitReader;
#[doc = "Field `reg_gpio_16_ie` writer - "]
pub type RegGpio16IeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_16_smt` reader - "]
pub type RegGpio16SmtR = crate::BitReader;
#[doc = "Field `reg_gpio_16_smt` writer - "]
pub type RegGpio16SmtW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_16_drv` reader - "]
pub type RegGpio16DrvR = crate::FieldReader;
#[doc = "Field `reg_gpio_16_drv` writer - "]
pub type RegGpio16DrvW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `reg_gpio_16_pu` reader - "]
pub type RegGpio16PuR = crate::BitReader;
#[doc = "Field `reg_gpio_16_pu` writer - "]
pub type RegGpio16PuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_16_pd` reader - "]
pub type RegGpio16PdR = crate::BitReader;
#[doc = "Field `reg_gpio_16_pd` writer - "]
pub type RegGpio16PdW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_16_oe` reader - "]
pub type RegGpio16OeR = crate::BitReader;
#[doc = "Field `reg_gpio_16_oe` writer - "]
pub type RegGpio16OeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_16_func_sel` reader - "]
pub type RegGpio16FuncSelR = crate::FieldReader;
#[doc = "Field `reg_gpio_16_func_sel` writer - "]
pub type RegGpio16FuncSelW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Field `reg_gpio_16_int_mode_set` reader - "]
pub type RegGpio16IntModeSetR = crate::FieldReader;
#[doc = "Field `reg_gpio_16_int_mode_set` writer - "]
pub type RegGpio16IntModeSetW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `reg_gpio_16_int_clr` reader - "]
pub type RegGpio16IntClrR = crate::BitReader;
#[doc = "Field `reg_gpio_16_int_clr` writer - "]
pub type RegGpio16IntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `gpio_16_int_stat` reader - "]
pub type Gpio16IntStatR = crate::BitReader;
#[doc = "Field `reg_gpio_16_int_mask` reader - "]
pub type RegGpio16IntMaskR = crate::BitReader;
#[doc = "Field `reg_gpio_16_int_mask` writer - "]
pub type RegGpio16IntMaskW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_16_o` reader - "]
pub type RegGpio16OR = crate::BitReader;
#[doc = "Field `reg_gpio_16_o` writer - "]
pub type RegGpio16OW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_16_set` reader - "]
pub type RegGpio16SetR = crate::BitReader;
#[doc = "Field `reg_gpio_16_set` writer - "]
pub type RegGpio16SetW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_16_clr` reader - "]
pub type RegGpio16ClrR = crate::BitReader;
#[doc = "Field `reg_gpio_16_clr` writer - "]
pub type RegGpio16ClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_16_i` reader - "]
pub type RegGpio16IR = crate::BitReader;
#[doc = "Field `reg_gpio_16_mode` reader - "]
pub type RegGpio16ModeR = crate::FieldReader;
#[doc = "Field `reg_gpio_16_mode` writer - "]
pub type RegGpio16ModeW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_16_ie(&self) -> RegGpio16IeR {
        RegGpio16IeR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_16_smt(&self) -> RegGpio16SmtR {
        RegGpio16SmtR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_16_drv(&self) -> RegGpio16DrvR {
        RegGpio16DrvR::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_16_pu(&self) -> RegGpio16PuR {
        RegGpio16PuR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_16_pd(&self) -> RegGpio16PdR {
        RegGpio16PdR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn reg_gpio_16_oe(&self) -> RegGpio16OeR {
        RegGpio16OeR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn reg_gpio_16_func_sel(&self) -> RegGpio16FuncSelR {
        RegGpio16FuncSelR::new(((self.bits >> 8) & 0x1f) as u8)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn reg_gpio_16_int_mode_set(&self) -> RegGpio16IntModeSetR {
        RegGpio16IntModeSetR::new(((self.bits >> 16) & 0x0f) as u8)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn reg_gpio_16_int_clr(&self) -> RegGpio16IntClrR {
        RegGpio16IntClrR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn gpio_16_int_stat(&self) -> Gpio16IntStatR {
        Gpio16IntStatR::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn reg_gpio_16_int_mask(&self) -> RegGpio16IntMaskR {
        RegGpio16IntMaskR::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn reg_gpio_16_o(&self) -> RegGpio16OR {
        RegGpio16OR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn reg_gpio_16_set(&self) -> RegGpio16SetR {
        RegGpio16SetR::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn reg_gpio_16_clr(&self) -> RegGpio16ClrR {
        RegGpio16ClrR::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn reg_gpio_16_i(&self) -> RegGpio16IR {
        RegGpio16IR::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bits 30:31"]
    #[inline(always)]
    pub fn reg_gpio_16_mode(&self) -> RegGpio16ModeR {
        RegGpio16ModeR::new(((self.bits >> 30) & 3) as u8)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_16_ie(&mut self) -> RegGpio16IeW<'_, GpioCfg16Spec> {
        RegGpio16IeW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_16_smt(&mut self) -> RegGpio16SmtW<'_, GpioCfg16Spec> {
        RegGpio16SmtW::new(self, 1)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_16_drv(&mut self) -> RegGpio16DrvW<'_, GpioCfg16Spec> {
        RegGpio16DrvW::new(self, 2)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_16_pu(&mut self) -> RegGpio16PuW<'_, GpioCfg16Spec> {
        RegGpio16PuW::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_16_pd(&mut self) -> RegGpio16PdW<'_, GpioCfg16Spec> {
        RegGpio16PdW::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn reg_gpio_16_oe(&mut self) -> RegGpio16OeW<'_, GpioCfg16Spec> {
        RegGpio16OeW::new(self, 6)
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn reg_gpio_16_func_sel(&mut self) -> RegGpio16FuncSelW<'_, GpioCfg16Spec> {
        RegGpio16FuncSelW::new(self, 8)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn reg_gpio_16_int_mode_set(&mut self) -> RegGpio16IntModeSetW<'_, GpioCfg16Spec> {
        RegGpio16IntModeSetW::new(self, 16)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn reg_gpio_16_int_clr(&mut self) -> RegGpio16IntClrW<'_, GpioCfg16Spec> {
        RegGpio16IntClrW::new(self, 20)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn reg_gpio_16_int_mask(&mut self) -> RegGpio16IntMaskW<'_, GpioCfg16Spec> {
        RegGpio16IntMaskW::new(self, 22)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn reg_gpio_16_o(&mut self) -> RegGpio16OW<'_, GpioCfg16Spec> {
        RegGpio16OW::new(self, 24)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn reg_gpio_16_set(&mut self) -> RegGpio16SetW<'_, GpioCfg16Spec> {
        RegGpio16SetW::new(self, 25)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn reg_gpio_16_clr(&mut self) -> RegGpio16ClrW<'_, GpioCfg16Spec> {
        RegGpio16ClrW::new(self, 26)
    }
    #[doc = "Bits 30:31"]
    #[inline(always)]
    pub fn reg_gpio_16_mode(&mut self) -> RegGpio16ModeW<'_, GpioCfg16Spec> {
        RegGpio16ModeW::new(self, 30)
    }
}
#[doc = "gpio_cfg16 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg16::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg16::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpioCfg16Spec;
impl crate::RegisterSpec for GpioCfg16Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpio_cfg16::R`](R) reader structure"]
impl crate::Readable for GpioCfg16Spec {}
#[doc = "`write(|w| ..)` method takes [`gpio_cfg16::W`](W) writer structure"]
impl crate::Writable for GpioCfg16Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpio_cfg16 to value 0x0040_0b02"]
impl crate::Resettable for GpioCfg16Spec {
    const RESET_VALUE: u32 = 0x0040_0b02;
}
