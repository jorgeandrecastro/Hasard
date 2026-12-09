#[doc = "Register `gpio_cfg19` reader"]
pub type R = crate::R<GpioCfg19Spec>;
#[doc = "Register `gpio_cfg19` writer"]
pub type W = crate::W<GpioCfg19Spec>;
#[doc = "Field `reg_gpio_19_ie` reader - "]
pub type RegGpio19IeR = crate::BitReader;
#[doc = "Field `reg_gpio_19_ie` writer - "]
pub type RegGpio19IeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_19_smt` reader - "]
pub type RegGpio19SmtR = crate::BitReader;
#[doc = "Field `reg_gpio_19_smt` writer - "]
pub type RegGpio19SmtW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_19_drv` reader - "]
pub type RegGpio19DrvR = crate::FieldReader;
#[doc = "Field `reg_gpio_19_drv` writer - "]
pub type RegGpio19DrvW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `reg_gpio_19_pu` reader - "]
pub type RegGpio19PuR = crate::BitReader;
#[doc = "Field `reg_gpio_19_pu` writer - "]
pub type RegGpio19PuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_19_pd` reader - "]
pub type RegGpio19PdR = crate::BitReader;
#[doc = "Field `reg_gpio_19_pd` writer - "]
pub type RegGpio19PdW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_19_oe` reader - "]
pub type RegGpio19OeR = crate::BitReader;
#[doc = "Field `reg_gpio_19_oe` writer - "]
pub type RegGpio19OeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_19_func_sel` reader - "]
pub type RegGpio19FuncSelR = crate::FieldReader;
#[doc = "Field `reg_gpio_19_func_sel` writer - "]
pub type RegGpio19FuncSelW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Field `reg_gpio_19_int_mode_set` reader - "]
pub type RegGpio19IntModeSetR = crate::FieldReader;
#[doc = "Field `reg_gpio_19_int_mode_set` writer - "]
pub type RegGpio19IntModeSetW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `reg_gpio_19_int_clr` reader - "]
pub type RegGpio19IntClrR = crate::BitReader;
#[doc = "Field `reg_gpio_19_int_clr` writer - "]
pub type RegGpio19IntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `gpio_19_int_stat` reader - "]
pub type Gpio19IntStatR = crate::BitReader;
#[doc = "Field `reg_gpio_19_int_mask` reader - "]
pub type RegGpio19IntMaskR = crate::BitReader;
#[doc = "Field `reg_gpio_19_int_mask` writer - "]
pub type RegGpio19IntMaskW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_19_o` reader - "]
pub type RegGpio19OR = crate::BitReader;
#[doc = "Field `reg_gpio_19_o` writer - "]
pub type RegGpio19OW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_19_set` reader - "]
pub type RegGpio19SetR = crate::BitReader;
#[doc = "Field `reg_gpio_19_set` writer - "]
pub type RegGpio19SetW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_19_clr` reader - "]
pub type RegGpio19ClrR = crate::BitReader;
#[doc = "Field `reg_gpio_19_clr` writer - "]
pub type RegGpio19ClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_19_i` reader - "]
pub type RegGpio19IR = crate::BitReader;
#[doc = "Field `reg_gpio_19_mode` reader - "]
pub type RegGpio19ModeR = crate::FieldReader;
#[doc = "Field `reg_gpio_19_mode` writer - "]
pub type RegGpio19ModeW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_19_ie(&self) -> RegGpio19IeR {
        RegGpio19IeR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_19_smt(&self) -> RegGpio19SmtR {
        RegGpio19SmtR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_19_drv(&self) -> RegGpio19DrvR {
        RegGpio19DrvR::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_19_pu(&self) -> RegGpio19PuR {
        RegGpio19PuR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_19_pd(&self) -> RegGpio19PdR {
        RegGpio19PdR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn reg_gpio_19_oe(&self) -> RegGpio19OeR {
        RegGpio19OeR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn reg_gpio_19_func_sel(&self) -> RegGpio19FuncSelR {
        RegGpio19FuncSelR::new(((self.bits >> 8) & 0x1f) as u8)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn reg_gpio_19_int_mode_set(&self) -> RegGpio19IntModeSetR {
        RegGpio19IntModeSetR::new(((self.bits >> 16) & 0x0f) as u8)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn reg_gpio_19_int_clr(&self) -> RegGpio19IntClrR {
        RegGpio19IntClrR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn gpio_19_int_stat(&self) -> Gpio19IntStatR {
        Gpio19IntStatR::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn reg_gpio_19_int_mask(&self) -> RegGpio19IntMaskR {
        RegGpio19IntMaskR::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn reg_gpio_19_o(&self) -> RegGpio19OR {
        RegGpio19OR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn reg_gpio_19_set(&self) -> RegGpio19SetR {
        RegGpio19SetR::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn reg_gpio_19_clr(&self) -> RegGpio19ClrR {
        RegGpio19ClrR::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn reg_gpio_19_i(&self) -> RegGpio19IR {
        RegGpio19IR::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bits 30:31"]
    #[inline(always)]
    pub fn reg_gpio_19_mode(&self) -> RegGpio19ModeR {
        RegGpio19ModeR::new(((self.bits >> 30) & 3) as u8)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_19_ie(&mut self) -> RegGpio19IeW<'_, GpioCfg19Spec> {
        RegGpio19IeW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_19_smt(&mut self) -> RegGpio19SmtW<'_, GpioCfg19Spec> {
        RegGpio19SmtW::new(self, 1)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_19_drv(&mut self) -> RegGpio19DrvW<'_, GpioCfg19Spec> {
        RegGpio19DrvW::new(self, 2)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_19_pu(&mut self) -> RegGpio19PuW<'_, GpioCfg19Spec> {
        RegGpio19PuW::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_19_pd(&mut self) -> RegGpio19PdW<'_, GpioCfg19Spec> {
        RegGpio19PdW::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn reg_gpio_19_oe(&mut self) -> RegGpio19OeW<'_, GpioCfg19Spec> {
        RegGpio19OeW::new(self, 6)
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn reg_gpio_19_func_sel(&mut self) -> RegGpio19FuncSelW<'_, GpioCfg19Spec> {
        RegGpio19FuncSelW::new(self, 8)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn reg_gpio_19_int_mode_set(&mut self) -> RegGpio19IntModeSetW<'_, GpioCfg19Spec> {
        RegGpio19IntModeSetW::new(self, 16)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn reg_gpio_19_int_clr(&mut self) -> RegGpio19IntClrW<'_, GpioCfg19Spec> {
        RegGpio19IntClrW::new(self, 20)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn reg_gpio_19_int_mask(&mut self) -> RegGpio19IntMaskW<'_, GpioCfg19Spec> {
        RegGpio19IntMaskW::new(self, 22)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn reg_gpio_19_o(&mut self) -> RegGpio19OW<'_, GpioCfg19Spec> {
        RegGpio19OW::new(self, 24)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn reg_gpio_19_set(&mut self) -> RegGpio19SetW<'_, GpioCfg19Spec> {
        RegGpio19SetW::new(self, 25)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn reg_gpio_19_clr(&mut self) -> RegGpio19ClrW<'_, GpioCfg19Spec> {
        RegGpio19ClrW::new(self, 26)
    }
    #[doc = "Bits 30:31"]
    #[inline(always)]
    pub fn reg_gpio_19_mode(&mut self) -> RegGpio19ModeW<'_, GpioCfg19Spec> {
        RegGpio19ModeW::new(self, 30)
    }
}
#[doc = "gpio_cfg19 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg19::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg19::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpioCfg19Spec;
impl crate::RegisterSpec for GpioCfg19Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpio_cfg19::R`](R) reader structure"]
impl crate::Readable for GpioCfg19Spec {}
#[doc = "`write(|w| ..)` method takes [`gpio_cfg19::W`](W) writer structure"]
impl crate::Writable for GpioCfg19Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpio_cfg19 to value 0x0040_0b02"]
impl crate::Resettable for GpioCfg19Spec {
    const RESET_VALUE: u32 = 0x0040_0b02;
}
