#[doc = "Register `gpio_cfg17` reader"]
pub type R = crate::R<GpioCfg17Spec>;
#[doc = "Register `gpio_cfg17` writer"]
pub type W = crate::W<GpioCfg17Spec>;
#[doc = "Field `reg_gpio_17_ie` reader - "]
pub type RegGpio17IeR = crate::BitReader;
#[doc = "Field `reg_gpio_17_ie` writer - "]
pub type RegGpio17IeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_17_smt` reader - "]
pub type RegGpio17SmtR = crate::BitReader;
#[doc = "Field `reg_gpio_17_smt` writer - "]
pub type RegGpio17SmtW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_17_drv` reader - "]
pub type RegGpio17DrvR = crate::FieldReader;
#[doc = "Field `reg_gpio_17_drv` writer - "]
pub type RegGpio17DrvW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `reg_gpio_17_pu` reader - "]
pub type RegGpio17PuR = crate::BitReader;
#[doc = "Field `reg_gpio_17_pu` writer - "]
pub type RegGpio17PuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_17_pd` reader - "]
pub type RegGpio17PdR = crate::BitReader;
#[doc = "Field `reg_gpio_17_pd` writer - "]
pub type RegGpio17PdW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_17_oe` reader - "]
pub type RegGpio17OeR = crate::BitReader;
#[doc = "Field `reg_gpio_17_oe` writer - "]
pub type RegGpio17OeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_17_func_sel` reader - "]
pub type RegGpio17FuncSelR = crate::FieldReader;
#[doc = "Field `reg_gpio_17_func_sel` writer - "]
pub type RegGpio17FuncSelW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Field `reg_gpio_17_int_mode_set` reader - "]
pub type RegGpio17IntModeSetR = crate::FieldReader;
#[doc = "Field `reg_gpio_17_int_mode_set` writer - "]
pub type RegGpio17IntModeSetW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `reg_gpio_17_int_clr` reader - "]
pub type RegGpio17IntClrR = crate::BitReader;
#[doc = "Field `reg_gpio_17_int_clr` writer - "]
pub type RegGpio17IntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `gpio_17_int_stat` reader - "]
pub type Gpio17IntStatR = crate::BitReader;
#[doc = "Field `reg_gpio_17_int_mask` reader - "]
pub type RegGpio17IntMaskR = crate::BitReader;
#[doc = "Field `reg_gpio_17_int_mask` writer - "]
pub type RegGpio17IntMaskW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_17_o` reader - "]
pub type RegGpio17OR = crate::BitReader;
#[doc = "Field `reg_gpio_17_o` writer - "]
pub type RegGpio17OW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_17_set` reader - "]
pub type RegGpio17SetR = crate::BitReader;
#[doc = "Field `reg_gpio_17_set` writer - "]
pub type RegGpio17SetW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_17_clr` reader - "]
pub type RegGpio17ClrR = crate::BitReader;
#[doc = "Field `reg_gpio_17_clr` writer - "]
pub type RegGpio17ClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_17_i` reader - "]
pub type RegGpio17IR = crate::BitReader;
#[doc = "Field `reg_gpio_17_mode` reader - "]
pub type RegGpio17ModeR = crate::FieldReader;
#[doc = "Field `reg_gpio_17_mode` writer - "]
pub type RegGpio17ModeW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_17_ie(&self) -> RegGpio17IeR {
        RegGpio17IeR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_17_smt(&self) -> RegGpio17SmtR {
        RegGpio17SmtR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_17_drv(&self) -> RegGpio17DrvR {
        RegGpio17DrvR::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_17_pu(&self) -> RegGpio17PuR {
        RegGpio17PuR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_17_pd(&self) -> RegGpio17PdR {
        RegGpio17PdR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn reg_gpio_17_oe(&self) -> RegGpio17OeR {
        RegGpio17OeR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn reg_gpio_17_func_sel(&self) -> RegGpio17FuncSelR {
        RegGpio17FuncSelR::new(((self.bits >> 8) & 0x1f) as u8)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn reg_gpio_17_int_mode_set(&self) -> RegGpio17IntModeSetR {
        RegGpio17IntModeSetR::new(((self.bits >> 16) & 0x0f) as u8)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn reg_gpio_17_int_clr(&self) -> RegGpio17IntClrR {
        RegGpio17IntClrR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn gpio_17_int_stat(&self) -> Gpio17IntStatR {
        Gpio17IntStatR::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn reg_gpio_17_int_mask(&self) -> RegGpio17IntMaskR {
        RegGpio17IntMaskR::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn reg_gpio_17_o(&self) -> RegGpio17OR {
        RegGpio17OR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn reg_gpio_17_set(&self) -> RegGpio17SetR {
        RegGpio17SetR::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn reg_gpio_17_clr(&self) -> RegGpio17ClrR {
        RegGpio17ClrR::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn reg_gpio_17_i(&self) -> RegGpio17IR {
        RegGpio17IR::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bits 30:31"]
    #[inline(always)]
    pub fn reg_gpio_17_mode(&self) -> RegGpio17ModeR {
        RegGpio17ModeR::new(((self.bits >> 30) & 3) as u8)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_17_ie(&mut self) -> RegGpio17IeW<'_, GpioCfg17Spec> {
        RegGpio17IeW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_17_smt(&mut self) -> RegGpio17SmtW<'_, GpioCfg17Spec> {
        RegGpio17SmtW::new(self, 1)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_17_drv(&mut self) -> RegGpio17DrvW<'_, GpioCfg17Spec> {
        RegGpio17DrvW::new(self, 2)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_17_pu(&mut self) -> RegGpio17PuW<'_, GpioCfg17Spec> {
        RegGpio17PuW::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_17_pd(&mut self) -> RegGpio17PdW<'_, GpioCfg17Spec> {
        RegGpio17PdW::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn reg_gpio_17_oe(&mut self) -> RegGpio17OeW<'_, GpioCfg17Spec> {
        RegGpio17OeW::new(self, 6)
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn reg_gpio_17_func_sel(&mut self) -> RegGpio17FuncSelW<'_, GpioCfg17Spec> {
        RegGpio17FuncSelW::new(self, 8)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn reg_gpio_17_int_mode_set(&mut self) -> RegGpio17IntModeSetW<'_, GpioCfg17Spec> {
        RegGpio17IntModeSetW::new(self, 16)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn reg_gpio_17_int_clr(&mut self) -> RegGpio17IntClrW<'_, GpioCfg17Spec> {
        RegGpio17IntClrW::new(self, 20)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn reg_gpio_17_int_mask(&mut self) -> RegGpio17IntMaskW<'_, GpioCfg17Spec> {
        RegGpio17IntMaskW::new(self, 22)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn reg_gpio_17_o(&mut self) -> RegGpio17OW<'_, GpioCfg17Spec> {
        RegGpio17OW::new(self, 24)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn reg_gpio_17_set(&mut self) -> RegGpio17SetW<'_, GpioCfg17Spec> {
        RegGpio17SetW::new(self, 25)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn reg_gpio_17_clr(&mut self) -> RegGpio17ClrW<'_, GpioCfg17Spec> {
        RegGpio17ClrW::new(self, 26)
    }
    #[doc = "Bits 30:31"]
    #[inline(always)]
    pub fn reg_gpio_17_mode(&mut self) -> RegGpio17ModeW<'_, GpioCfg17Spec> {
        RegGpio17ModeW::new(self, 30)
    }
}
#[doc = "gpio_cfg17 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg17::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg17::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpioCfg17Spec;
impl crate::RegisterSpec for GpioCfg17Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpio_cfg17::R`](R) reader structure"]
impl crate::Readable for GpioCfg17Spec {}
#[doc = "`write(|w| ..)` method takes [`gpio_cfg17::W`](W) writer structure"]
impl crate::Writable for GpioCfg17Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpio_cfg17 to value 0x0040_0b02"]
impl crate::Resettable for GpioCfg17Spec {
    const RESET_VALUE: u32 = 0x0040_0b02;
}
