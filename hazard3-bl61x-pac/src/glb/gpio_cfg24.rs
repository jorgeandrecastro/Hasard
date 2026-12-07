#[doc = "Register `gpio_cfg24` reader"]
pub type R = crate::R<GpioCfg24Spec>;
#[doc = "Register `gpio_cfg24` writer"]
pub type W = crate::W<GpioCfg24Spec>;
#[doc = "Field `reg_gpio_24_ie` reader - "]
pub type RegGpio24IeR = crate::BitReader;
#[doc = "Field `reg_gpio_24_ie` writer - "]
pub type RegGpio24IeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_24_smt` reader - "]
pub type RegGpio24SmtR = crate::BitReader;
#[doc = "Field `reg_gpio_24_smt` writer - "]
pub type RegGpio24SmtW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_24_drv` reader - "]
pub type RegGpio24DrvR = crate::FieldReader;
#[doc = "Field `reg_gpio_24_drv` writer - "]
pub type RegGpio24DrvW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `reg_gpio_24_pu` reader - "]
pub type RegGpio24PuR = crate::BitReader;
#[doc = "Field `reg_gpio_24_pu` writer - "]
pub type RegGpio24PuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_24_pd` reader - "]
pub type RegGpio24PdR = crate::BitReader;
#[doc = "Field `reg_gpio_24_pd` writer - "]
pub type RegGpio24PdW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_24_oe` reader - "]
pub type RegGpio24OeR = crate::BitReader;
#[doc = "Field `reg_gpio_24_oe` writer - "]
pub type RegGpio24OeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_24_func_sel` reader - "]
pub type RegGpio24FuncSelR = crate::FieldReader;
#[doc = "Field `reg_gpio_24_func_sel` writer - "]
pub type RegGpio24FuncSelW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Field `reg_gpio_24_int_mode_set` reader - "]
pub type RegGpio24IntModeSetR = crate::FieldReader;
#[doc = "Field `reg_gpio_24_int_mode_set` writer - "]
pub type RegGpio24IntModeSetW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `reg_gpio_24_int_clr` reader - "]
pub type RegGpio24IntClrR = crate::BitReader;
#[doc = "Field `reg_gpio_24_int_clr` writer - "]
pub type RegGpio24IntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `gpio_24_int_stat` reader - "]
pub type Gpio24IntStatR = crate::BitReader;
#[doc = "Field `reg_gpio_24_int_mask` reader - "]
pub type RegGpio24IntMaskR = crate::BitReader;
#[doc = "Field `reg_gpio_24_int_mask` writer - "]
pub type RegGpio24IntMaskW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_24_o` reader - "]
pub type RegGpio24OR = crate::BitReader;
#[doc = "Field `reg_gpio_24_o` writer - "]
pub type RegGpio24OW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_24_set` reader - "]
pub type RegGpio24SetR = crate::BitReader;
#[doc = "Field `reg_gpio_24_set` writer - "]
pub type RegGpio24SetW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_24_clr` reader - "]
pub type RegGpio24ClrR = crate::BitReader;
#[doc = "Field `reg_gpio_24_clr` writer - "]
pub type RegGpio24ClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_24_i` reader - "]
pub type RegGpio24IR = crate::BitReader;
#[doc = "Field `reg_gpio_24_mode` reader - "]
pub type RegGpio24ModeR = crate::FieldReader;
#[doc = "Field `reg_gpio_24_mode` writer - "]
pub type RegGpio24ModeW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_24_ie(&self) -> RegGpio24IeR {
        RegGpio24IeR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_24_smt(&self) -> RegGpio24SmtR {
        RegGpio24SmtR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_24_drv(&self) -> RegGpio24DrvR {
        RegGpio24DrvR::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_24_pu(&self) -> RegGpio24PuR {
        RegGpio24PuR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_24_pd(&self) -> RegGpio24PdR {
        RegGpio24PdR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn reg_gpio_24_oe(&self) -> RegGpio24OeR {
        RegGpio24OeR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn reg_gpio_24_func_sel(&self) -> RegGpio24FuncSelR {
        RegGpio24FuncSelR::new(((self.bits >> 8) & 0x1f) as u8)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn reg_gpio_24_int_mode_set(&self) -> RegGpio24IntModeSetR {
        RegGpio24IntModeSetR::new(((self.bits >> 16) & 0x0f) as u8)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn reg_gpio_24_int_clr(&self) -> RegGpio24IntClrR {
        RegGpio24IntClrR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn gpio_24_int_stat(&self) -> Gpio24IntStatR {
        Gpio24IntStatR::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn reg_gpio_24_int_mask(&self) -> RegGpio24IntMaskR {
        RegGpio24IntMaskR::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn reg_gpio_24_o(&self) -> RegGpio24OR {
        RegGpio24OR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn reg_gpio_24_set(&self) -> RegGpio24SetR {
        RegGpio24SetR::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn reg_gpio_24_clr(&self) -> RegGpio24ClrR {
        RegGpio24ClrR::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn reg_gpio_24_i(&self) -> RegGpio24IR {
        RegGpio24IR::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bits 30:31"]
    #[inline(always)]
    pub fn reg_gpio_24_mode(&self) -> RegGpio24ModeR {
        RegGpio24ModeR::new(((self.bits >> 30) & 3) as u8)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_24_ie(&mut self) -> RegGpio24IeW<'_, GpioCfg24Spec> {
        RegGpio24IeW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_24_smt(&mut self) -> RegGpio24SmtW<'_, GpioCfg24Spec> {
        RegGpio24SmtW::new(self, 1)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_24_drv(&mut self) -> RegGpio24DrvW<'_, GpioCfg24Spec> {
        RegGpio24DrvW::new(self, 2)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_24_pu(&mut self) -> RegGpio24PuW<'_, GpioCfg24Spec> {
        RegGpio24PuW::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_24_pd(&mut self) -> RegGpio24PdW<'_, GpioCfg24Spec> {
        RegGpio24PdW::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn reg_gpio_24_oe(&mut self) -> RegGpio24OeW<'_, GpioCfg24Spec> {
        RegGpio24OeW::new(self, 6)
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn reg_gpio_24_func_sel(&mut self) -> RegGpio24FuncSelW<'_, GpioCfg24Spec> {
        RegGpio24FuncSelW::new(self, 8)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn reg_gpio_24_int_mode_set(&mut self) -> RegGpio24IntModeSetW<'_, GpioCfg24Spec> {
        RegGpio24IntModeSetW::new(self, 16)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn reg_gpio_24_int_clr(&mut self) -> RegGpio24IntClrW<'_, GpioCfg24Spec> {
        RegGpio24IntClrW::new(self, 20)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn reg_gpio_24_int_mask(&mut self) -> RegGpio24IntMaskW<'_, GpioCfg24Spec> {
        RegGpio24IntMaskW::new(self, 22)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn reg_gpio_24_o(&mut self) -> RegGpio24OW<'_, GpioCfg24Spec> {
        RegGpio24OW::new(self, 24)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn reg_gpio_24_set(&mut self) -> RegGpio24SetW<'_, GpioCfg24Spec> {
        RegGpio24SetW::new(self, 25)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn reg_gpio_24_clr(&mut self) -> RegGpio24ClrW<'_, GpioCfg24Spec> {
        RegGpio24ClrW::new(self, 26)
    }
    #[doc = "Bits 30:31"]
    #[inline(always)]
    pub fn reg_gpio_24_mode(&mut self) -> RegGpio24ModeW<'_, GpioCfg24Spec> {
        RegGpio24ModeW::new(self, 30)
    }
}
#[doc = "gpio_cfg24 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg24::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg24::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpioCfg24Spec;
impl crate::RegisterSpec for GpioCfg24Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpio_cfg24::R`](R) reader structure"]
impl crate::Readable for GpioCfg24Spec {}
#[doc = "`write(|w| ..)` method takes [`gpio_cfg24::W`](W) writer structure"]
impl crate::Writable for GpioCfg24Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpio_cfg24 to value 0x0040_0b02"]
impl crate::Resettable for GpioCfg24Spec {
    const RESET_VALUE: u32 = 0x0040_0b02;
}
