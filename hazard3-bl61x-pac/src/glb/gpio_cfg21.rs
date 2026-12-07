#[doc = "Register `gpio_cfg21` reader"]
pub type R = crate::R<GpioCfg21Spec>;
#[doc = "Register `gpio_cfg21` writer"]
pub type W = crate::W<GpioCfg21Spec>;
#[doc = "Field `reg_gpio_21_ie` reader - "]
pub type RegGpio21IeR = crate::BitReader;
#[doc = "Field `reg_gpio_21_ie` writer - "]
pub type RegGpio21IeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_21_smt` reader - "]
pub type RegGpio21SmtR = crate::BitReader;
#[doc = "Field `reg_gpio_21_smt` writer - "]
pub type RegGpio21SmtW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_21_drv` reader - "]
pub type RegGpio21DrvR = crate::FieldReader;
#[doc = "Field `reg_gpio_21_drv` writer - "]
pub type RegGpio21DrvW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `reg_gpio_21_pu` reader - "]
pub type RegGpio21PuR = crate::BitReader;
#[doc = "Field `reg_gpio_21_pu` writer - "]
pub type RegGpio21PuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_21_pd` reader - "]
pub type RegGpio21PdR = crate::BitReader;
#[doc = "Field `reg_gpio_21_pd` writer - "]
pub type RegGpio21PdW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_21_oe` reader - "]
pub type RegGpio21OeR = crate::BitReader;
#[doc = "Field `reg_gpio_21_oe` writer - "]
pub type RegGpio21OeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_21_func_sel` reader - "]
pub type RegGpio21FuncSelR = crate::FieldReader;
#[doc = "Field `reg_gpio_21_func_sel` writer - "]
pub type RegGpio21FuncSelW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Field `reg_gpio_21_int_mode_set` reader - "]
pub type RegGpio21IntModeSetR = crate::FieldReader;
#[doc = "Field `reg_gpio_21_int_mode_set` writer - "]
pub type RegGpio21IntModeSetW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `reg_gpio_21_int_clr` reader - "]
pub type RegGpio21IntClrR = crate::BitReader;
#[doc = "Field `reg_gpio_21_int_clr` writer - "]
pub type RegGpio21IntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `gpio_21_int_stat` reader - "]
pub type Gpio21IntStatR = crate::BitReader;
#[doc = "Field `reg_gpio_21_int_mask` reader - "]
pub type RegGpio21IntMaskR = crate::BitReader;
#[doc = "Field `reg_gpio_21_int_mask` writer - "]
pub type RegGpio21IntMaskW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_21_o` reader - "]
pub type RegGpio21OR = crate::BitReader;
#[doc = "Field `reg_gpio_21_o` writer - "]
pub type RegGpio21OW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_21_set` reader - "]
pub type RegGpio21SetR = crate::BitReader;
#[doc = "Field `reg_gpio_21_set` writer - "]
pub type RegGpio21SetW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_21_clr` reader - "]
pub type RegGpio21ClrR = crate::BitReader;
#[doc = "Field `reg_gpio_21_clr` writer - "]
pub type RegGpio21ClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_21_i` reader - "]
pub type RegGpio21IR = crate::BitReader;
#[doc = "Field `reg_gpio_21_mode` reader - "]
pub type RegGpio21ModeR = crate::FieldReader;
#[doc = "Field `reg_gpio_21_mode` writer - "]
pub type RegGpio21ModeW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_21_ie(&self) -> RegGpio21IeR {
        RegGpio21IeR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_21_smt(&self) -> RegGpio21SmtR {
        RegGpio21SmtR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_21_drv(&self) -> RegGpio21DrvR {
        RegGpio21DrvR::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_21_pu(&self) -> RegGpio21PuR {
        RegGpio21PuR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_21_pd(&self) -> RegGpio21PdR {
        RegGpio21PdR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn reg_gpio_21_oe(&self) -> RegGpio21OeR {
        RegGpio21OeR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn reg_gpio_21_func_sel(&self) -> RegGpio21FuncSelR {
        RegGpio21FuncSelR::new(((self.bits >> 8) & 0x1f) as u8)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn reg_gpio_21_int_mode_set(&self) -> RegGpio21IntModeSetR {
        RegGpio21IntModeSetR::new(((self.bits >> 16) & 0x0f) as u8)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn reg_gpio_21_int_clr(&self) -> RegGpio21IntClrR {
        RegGpio21IntClrR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn gpio_21_int_stat(&self) -> Gpio21IntStatR {
        Gpio21IntStatR::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn reg_gpio_21_int_mask(&self) -> RegGpio21IntMaskR {
        RegGpio21IntMaskR::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn reg_gpio_21_o(&self) -> RegGpio21OR {
        RegGpio21OR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn reg_gpio_21_set(&self) -> RegGpio21SetR {
        RegGpio21SetR::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn reg_gpio_21_clr(&self) -> RegGpio21ClrR {
        RegGpio21ClrR::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn reg_gpio_21_i(&self) -> RegGpio21IR {
        RegGpio21IR::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bits 30:31"]
    #[inline(always)]
    pub fn reg_gpio_21_mode(&self) -> RegGpio21ModeR {
        RegGpio21ModeR::new(((self.bits >> 30) & 3) as u8)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_21_ie(&mut self) -> RegGpio21IeW<'_, GpioCfg21Spec> {
        RegGpio21IeW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_21_smt(&mut self) -> RegGpio21SmtW<'_, GpioCfg21Spec> {
        RegGpio21SmtW::new(self, 1)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_21_drv(&mut self) -> RegGpio21DrvW<'_, GpioCfg21Spec> {
        RegGpio21DrvW::new(self, 2)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_21_pu(&mut self) -> RegGpio21PuW<'_, GpioCfg21Spec> {
        RegGpio21PuW::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_21_pd(&mut self) -> RegGpio21PdW<'_, GpioCfg21Spec> {
        RegGpio21PdW::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn reg_gpio_21_oe(&mut self) -> RegGpio21OeW<'_, GpioCfg21Spec> {
        RegGpio21OeW::new(self, 6)
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn reg_gpio_21_func_sel(&mut self) -> RegGpio21FuncSelW<'_, GpioCfg21Spec> {
        RegGpio21FuncSelW::new(self, 8)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn reg_gpio_21_int_mode_set(&mut self) -> RegGpio21IntModeSetW<'_, GpioCfg21Spec> {
        RegGpio21IntModeSetW::new(self, 16)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn reg_gpio_21_int_clr(&mut self) -> RegGpio21IntClrW<'_, GpioCfg21Spec> {
        RegGpio21IntClrW::new(self, 20)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn reg_gpio_21_int_mask(&mut self) -> RegGpio21IntMaskW<'_, GpioCfg21Spec> {
        RegGpio21IntMaskW::new(self, 22)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn reg_gpio_21_o(&mut self) -> RegGpio21OW<'_, GpioCfg21Spec> {
        RegGpio21OW::new(self, 24)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn reg_gpio_21_set(&mut self) -> RegGpio21SetW<'_, GpioCfg21Spec> {
        RegGpio21SetW::new(self, 25)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn reg_gpio_21_clr(&mut self) -> RegGpio21ClrW<'_, GpioCfg21Spec> {
        RegGpio21ClrW::new(self, 26)
    }
    #[doc = "Bits 30:31"]
    #[inline(always)]
    pub fn reg_gpio_21_mode(&mut self) -> RegGpio21ModeW<'_, GpioCfg21Spec> {
        RegGpio21ModeW::new(self, 30)
    }
}
#[doc = "gpio_cfg21 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg21::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg21::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpioCfg21Spec;
impl crate::RegisterSpec for GpioCfg21Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpio_cfg21::R`](R) reader structure"]
impl crate::Readable for GpioCfg21Spec {}
#[doc = "`write(|w| ..)` method takes [`gpio_cfg21::W`](W) writer structure"]
impl crate::Writable for GpioCfg21Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpio_cfg21 to value 0x0040_0b02"]
impl crate::Resettable for GpioCfg21Spec {
    const RESET_VALUE: u32 = 0x0040_0b02;
}
