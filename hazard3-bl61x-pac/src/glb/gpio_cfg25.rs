#[doc = "Register `gpio_cfg25` reader"]
pub type R = crate::R<GpioCfg25Spec>;
#[doc = "Register `gpio_cfg25` writer"]
pub type W = crate::W<GpioCfg25Spec>;
#[doc = "Field `reg_gpio_25_ie` reader - "]
pub type RegGpio25IeR = crate::BitReader;
#[doc = "Field `reg_gpio_25_ie` writer - "]
pub type RegGpio25IeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_25_smt` reader - "]
pub type RegGpio25SmtR = crate::BitReader;
#[doc = "Field `reg_gpio_25_smt` writer - "]
pub type RegGpio25SmtW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_25_drv` reader - "]
pub type RegGpio25DrvR = crate::FieldReader;
#[doc = "Field `reg_gpio_25_drv` writer - "]
pub type RegGpio25DrvW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `reg_gpio_25_pu` reader - "]
pub type RegGpio25PuR = crate::BitReader;
#[doc = "Field `reg_gpio_25_pu` writer - "]
pub type RegGpio25PuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_25_pd` reader - "]
pub type RegGpio25PdR = crate::BitReader;
#[doc = "Field `reg_gpio_25_pd` writer - "]
pub type RegGpio25PdW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_25_oe` reader - "]
pub type RegGpio25OeR = crate::BitReader;
#[doc = "Field `reg_gpio_25_oe` writer - "]
pub type RegGpio25OeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_25_func_sel` reader - "]
pub type RegGpio25FuncSelR = crate::FieldReader;
#[doc = "Field `reg_gpio_25_func_sel` writer - "]
pub type RegGpio25FuncSelW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Field `reg_gpio_25_int_mode_set` reader - "]
pub type RegGpio25IntModeSetR = crate::FieldReader;
#[doc = "Field `reg_gpio_25_int_mode_set` writer - "]
pub type RegGpio25IntModeSetW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `reg_gpio_25_int_clr` reader - "]
pub type RegGpio25IntClrR = crate::BitReader;
#[doc = "Field `reg_gpio_25_int_clr` writer - "]
pub type RegGpio25IntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `gpio_25_int_stat` reader - "]
pub type Gpio25IntStatR = crate::BitReader;
#[doc = "Field `reg_gpio_25_int_mask` reader - "]
pub type RegGpio25IntMaskR = crate::BitReader;
#[doc = "Field `reg_gpio_25_int_mask` writer - "]
pub type RegGpio25IntMaskW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_25_o` reader - "]
pub type RegGpio25OR = crate::BitReader;
#[doc = "Field `reg_gpio_25_o` writer - "]
pub type RegGpio25OW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_25_set` reader - "]
pub type RegGpio25SetR = crate::BitReader;
#[doc = "Field `reg_gpio_25_set` writer - "]
pub type RegGpio25SetW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_25_clr` reader - "]
pub type RegGpio25ClrR = crate::BitReader;
#[doc = "Field `reg_gpio_25_clr` writer - "]
pub type RegGpio25ClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_25_i` reader - "]
pub type RegGpio25IR = crate::BitReader;
#[doc = "Field `reg_gpio_25_mode` reader - "]
pub type RegGpio25ModeR = crate::FieldReader;
#[doc = "Field `reg_gpio_25_mode` writer - "]
pub type RegGpio25ModeW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_25_ie(&self) -> RegGpio25IeR {
        RegGpio25IeR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_25_smt(&self) -> RegGpio25SmtR {
        RegGpio25SmtR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_25_drv(&self) -> RegGpio25DrvR {
        RegGpio25DrvR::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_25_pu(&self) -> RegGpio25PuR {
        RegGpio25PuR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_25_pd(&self) -> RegGpio25PdR {
        RegGpio25PdR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn reg_gpio_25_oe(&self) -> RegGpio25OeR {
        RegGpio25OeR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn reg_gpio_25_func_sel(&self) -> RegGpio25FuncSelR {
        RegGpio25FuncSelR::new(((self.bits >> 8) & 0x1f) as u8)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn reg_gpio_25_int_mode_set(&self) -> RegGpio25IntModeSetR {
        RegGpio25IntModeSetR::new(((self.bits >> 16) & 0x0f) as u8)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn reg_gpio_25_int_clr(&self) -> RegGpio25IntClrR {
        RegGpio25IntClrR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn gpio_25_int_stat(&self) -> Gpio25IntStatR {
        Gpio25IntStatR::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn reg_gpio_25_int_mask(&self) -> RegGpio25IntMaskR {
        RegGpio25IntMaskR::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn reg_gpio_25_o(&self) -> RegGpio25OR {
        RegGpio25OR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn reg_gpio_25_set(&self) -> RegGpio25SetR {
        RegGpio25SetR::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn reg_gpio_25_clr(&self) -> RegGpio25ClrR {
        RegGpio25ClrR::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn reg_gpio_25_i(&self) -> RegGpio25IR {
        RegGpio25IR::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bits 30:31"]
    #[inline(always)]
    pub fn reg_gpio_25_mode(&self) -> RegGpio25ModeR {
        RegGpio25ModeR::new(((self.bits >> 30) & 3) as u8)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_25_ie(&mut self) -> RegGpio25IeW<'_, GpioCfg25Spec> {
        RegGpio25IeW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_25_smt(&mut self) -> RegGpio25SmtW<'_, GpioCfg25Spec> {
        RegGpio25SmtW::new(self, 1)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_25_drv(&mut self) -> RegGpio25DrvW<'_, GpioCfg25Spec> {
        RegGpio25DrvW::new(self, 2)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_25_pu(&mut self) -> RegGpio25PuW<'_, GpioCfg25Spec> {
        RegGpio25PuW::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_25_pd(&mut self) -> RegGpio25PdW<'_, GpioCfg25Spec> {
        RegGpio25PdW::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn reg_gpio_25_oe(&mut self) -> RegGpio25OeW<'_, GpioCfg25Spec> {
        RegGpio25OeW::new(self, 6)
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn reg_gpio_25_func_sel(&mut self) -> RegGpio25FuncSelW<'_, GpioCfg25Spec> {
        RegGpio25FuncSelW::new(self, 8)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn reg_gpio_25_int_mode_set(&mut self) -> RegGpio25IntModeSetW<'_, GpioCfg25Spec> {
        RegGpio25IntModeSetW::new(self, 16)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn reg_gpio_25_int_clr(&mut self) -> RegGpio25IntClrW<'_, GpioCfg25Spec> {
        RegGpio25IntClrW::new(self, 20)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn reg_gpio_25_int_mask(&mut self) -> RegGpio25IntMaskW<'_, GpioCfg25Spec> {
        RegGpio25IntMaskW::new(self, 22)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn reg_gpio_25_o(&mut self) -> RegGpio25OW<'_, GpioCfg25Spec> {
        RegGpio25OW::new(self, 24)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn reg_gpio_25_set(&mut self) -> RegGpio25SetW<'_, GpioCfg25Spec> {
        RegGpio25SetW::new(self, 25)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn reg_gpio_25_clr(&mut self) -> RegGpio25ClrW<'_, GpioCfg25Spec> {
        RegGpio25ClrW::new(self, 26)
    }
    #[doc = "Bits 30:31"]
    #[inline(always)]
    pub fn reg_gpio_25_mode(&mut self) -> RegGpio25ModeW<'_, GpioCfg25Spec> {
        RegGpio25ModeW::new(self, 30)
    }
}
#[doc = "gpio_cfg25 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg25::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg25::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpioCfg25Spec;
impl crate::RegisterSpec for GpioCfg25Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpio_cfg25::R`](R) reader structure"]
impl crate::Readable for GpioCfg25Spec {}
#[doc = "`write(|w| ..)` method takes [`gpio_cfg25::W`](W) writer structure"]
impl crate::Writable for GpioCfg25Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpio_cfg25 to value 0x0040_0b02"]
impl crate::Resettable for GpioCfg25Spec {
    const RESET_VALUE: u32 = 0x0040_0b02;
}
