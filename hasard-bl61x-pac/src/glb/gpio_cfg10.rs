#[doc = "Register `gpio_cfg10` reader"]
pub type R = crate::R<GpioCfg10Spec>;
#[doc = "Register `gpio_cfg10` writer"]
pub type W = crate::W<GpioCfg10Spec>;
#[doc = "Field `reg_gpio_10_ie` reader - "]
pub type RegGpio10IeR = crate::BitReader;
#[doc = "Field `reg_gpio_10_ie` writer - "]
pub type RegGpio10IeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_10_smt` reader - "]
pub type RegGpio10SmtR = crate::BitReader;
#[doc = "Field `reg_gpio_10_smt` writer - "]
pub type RegGpio10SmtW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_10_drv` reader - "]
pub type RegGpio10DrvR = crate::FieldReader;
#[doc = "Field `reg_gpio_10_drv` writer - "]
pub type RegGpio10DrvW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `reg_gpio_10_pu` reader - "]
pub type RegGpio10PuR = crate::BitReader;
#[doc = "Field `reg_gpio_10_pu` writer - "]
pub type RegGpio10PuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_10_pd` reader - "]
pub type RegGpio10PdR = crate::BitReader;
#[doc = "Field `reg_gpio_10_pd` writer - "]
pub type RegGpio10PdW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_10_oe` reader - "]
pub type RegGpio10OeR = crate::BitReader;
#[doc = "Field `reg_gpio_10_oe` writer - "]
pub type RegGpio10OeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_10_func_sel` reader - "]
pub type RegGpio10FuncSelR = crate::FieldReader;
#[doc = "Field `reg_gpio_10_func_sel` writer - "]
pub type RegGpio10FuncSelW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Field `reg_gpio_10_int_mode_set` reader - "]
pub type RegGpio10IntModeSetR = crate::FieldReader;
#[doc = "Field `reg_gpio_10_int_mode_set` writer - "]
pub type RegGpio10IntModeSetW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `reg_gpio_10_int_clr` reader - "]
pub type RegGpio10IntClrR = crate::BitReader;
#[doc = "Field `reg_gpio_10_int_clr` writer - "]
pub type RegGpio10IntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `gpio_10_int_stat` reader - "]
pub type Gpio10IntStatR = crate::BitReader;
#[doc = "Field `reg_gpio_10_int_mask` reader - "]
pub type RegGpio10IntMaskR = crate::BitReader;
#[doc = "Field `reg_gpio_10_int_mask` writer - "]
pub type RegGpio10IntMaskW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_10_o` reader - "]
pub type RegGpio10OR = crate::BitReader;
#[doc = "Field `reg_gpio_10_o` writer - "]
pub type RegGpio10OW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_10_set` reader - "]
pub type RegGpio10SetR = crate::BitReader;
#[doc = "Field `reg_gpio_10_set` writer - "]
pub type RegGpio10SetW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_10_clr` reader - "]
pub type RegGpio10ClrR = crate::BitReader;
#[doc = "Field `reg_gpio_10_clr` writer - "]
pub type RegGpio10ClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_10_i` reader - "]
pub type RegGpio10IR = crate::BitReader;
#[doc = "Field `reg_gpio_10_mode` reader - "]
pub type RegGpio10ModeR = crate::FieldReader;
#[doc = "Field `reg_gpio_10_mode` writer - "]
pub type RegGpio10ModeW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_10_ie(&self) -> RegGpio10IeR {
        RegGpio10IeR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_10_smt(&self) -> RegGpio10SmtR {
        RegGpio10SmtR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_10_drv(&self) -> RegGpio10DrvR {
        RegGpio10DrvR::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_10_pu(&self) -> RegGpio10PuR {
        RegGpio10PuR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_10_pd(&self) -> RegGpio10PdR {
        RegGpio10PdR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn reg_gpio_10_oe(&self) -> RegGpio10OeR {
        RegGpio10OeR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn reg_gpio_10_func_sel(&self) -> RegGpio10FuncSelR {
        RegGpio10FuncSelR::new(((self.bits >> 8) & 0x1f) as u8)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn reg_gpio_10_int_mode_set(&self) -> RegGpio10IntModeSetR {
        RegGpio10IntModeSetR::new(((self.bits >> 16) & 0x0f) as u8)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn reg_gpio_10_int_clr(&self) -> RegGpio10IntClrR {
        RegGpio10IntClrR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn gpio_10_int_stat(&self) -> Gpio10IntStatR {
        Gpio10IntStatR::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn reg_gpio_10_int_mask(&self) -> RegGpio10IntMaskR {
        RegGpio10IntMaskR::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn reg_gpio_10_o(&self) -> RegGpio10OR {
        RegGpio10OR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn reg_gpio_10_set(&self) -> RegGpio10SetR {
        RegGpio10SetR::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn reg_gpio_10_clr(&self) -> RegGpio10ClrR {
        RegGpio10ClrR::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn reg_gpio_10_i(&self) -> RegGpio10IR {
        RegGpio10IR::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bits 30:31"]
    #[inline(always)]
    pub fn reg_gpio_10_mode(&self) -> RegGpio10ModeR {
        RegGpio10ModeR::new(((self.bits >> 30) & 3) as u8)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_10_ie(&mut self) -> RegGpio10IeW<'_, GpioCfg10Spec> {
        RegGpio10IeW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_10_smt(&mut self) -> RegGpio10SmtW<'_, GpioCfg10Spec> {
        RegGpio10SmtW::new(self, 1)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_10_drv(&mut self) -> RegGpio10DrvW<'_, GpioCfg10Spec> {
        RegGpio10DrvW::new(self, 2)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_10_pu(&mut self) -> RegGpio10PuW<'_, GpioCfg10Spec> {
        RegGpio10PuW::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_10_pd(&mut self) -> RegGpio10PdW<'_, GpioCfg10Spec> {
        RegGpio10PdW::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn reg_gpio_10_oe(&mut self) -> RegGpio10OeW<'_, GpioCfg10Spec> {
        RegGpio10OeW::new(self, 6)
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn reg_gpio_10_func_sel(&mut self) -> RegGpio10FuncSelW<'_, GpioCfg10Spec> {
        RegGpio10FuncSelW::new(self, 8)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn reg_gpio_10_int_mode_set(&mut self) -> RegGpio10IntModeSetW<'_, GpioCfg10Spec> {
        RegGpio10IntModeSetW::new(self, 16)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn reg_gpio_10_int_clr(&mut self) -> RegGpio10IntClrW<'_, GpioCfg10Spec> {
        RegGpio10IntClrW::new(self, 20)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn reg_gpio_10_int_mask(&mut self) -> RegGpio10IntMaskW<'_, GpioCfg10Spec> {
        RegGpio10IntMaskW::new(self, 22)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn reg_gpio_10_o(&mut self) -> RegGpio10OW<'_, GpioCfg10Spec> {
        RegGpio10OW::new(self, 24)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn reg_gpio_10_set(&mut self) -> RegGpio10SetW<'_, GpioCfg10Spec> {
        RegGpio10SetW::new(self, 25)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn reg_gpio_10_clr(&mut self) -> RegGpio10ClrW<'_, GpioCfg10Spec> {
        RegGpio10ClrW::new(self, 26)
    }
    #[doc = "Bits 30:31"]
    #[inline(always)]
    pub fn reg_gpio_10_mode(&mut self) -> RegGpio10ModeW<'_, GpioCfg10Spec> {
        RegGpio10ModeW::new(self, 30)
    }
}
#[doc = "gpio_cfg10 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg10::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg10::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpioCfg10Spec;
impl crate::RegisterSpec for GpioCfg10Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpio_cfg10::R`](R) reader structure"]
impl crate::Readable for GpioCfg10Spec {}
#[doc = "`write(|w| ..)` method takes [`gpio_cfg10::W`](W) writer structure"]
impl crate::Writable for GpioCfg10Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpio_cfg10 to value 0x0040_0f03"]
impl crate::Resettable for GpioCfg10Spec {
    const RESET_VALUE: u32 = 0x0040_0f03;
}
