#[doc = "Register `gpio_cfg27` reader"]
pub type R = crate::R<GpioCfg27Spec>;
#[doc = "Register `gpio_cfg27` writer"]
pub type W = crate::W<GpioCfg27Spec>;
#[doc = "Field `reg_gpio_27_ie` reader - "]
pub type RegGpio27IeR = crate::BitReader;
#[doc = "Field `reg_gpio_27_ie` writer - "]
pub type RegGpio27IeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_27_smt` reader - "]
pub type RegGpio27SmtR = crate::BitReader;
#[doc = "Field `reg_gpio_27_smt` writer - "]
pub type RegGpio27SmtW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_27_drv` reader - "]
pub type RegGpio27DrvR = crate::FieldReader;
#[doc = "Field `reg_gpio_27_drv` writer - "]
pub type RegGpio27DrvW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `reg_gpio_27_pu` reader - "]
pub type RegGpio27PuR = crate::BitReader;
#[doc = "Field `reg_gpio_27_pu` writer - "]
pub type RegGpio27PuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_27_pd` reader - "]
pub type RegGpio27PdR = crate::BitReader;
#[doc = "Field `reg_gpio_27_pd` writer - "]
pub type RegGpio27PdW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_27_oe` reader - "]
pub type RegGpio27OeR = crate::BitReader;
#[doc = "Field `reg_gpio_27_oe` writer - "]
pub type RegGpio27OeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_27_func_sel` reader - "]
pub type RegGpio27FuncSelR = crate::FieldReader;
#[doc = "Field `reg_gpio_27_func_sel` writer - "]
pub type RegGpio27FuncSelW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Field `reg_gpio_27_int_mode_set` reader - "]
pub type RegGpio27IntModeSetR = crate::FieldReader;
#[doc = "Field `reg_gpio_27_int_mode_set` writer - "]
pub type RegGpio27IntModeSetW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `reg_gpio_27_int_clr` reader - "]
pub type RegGpio27IntClrR = crate::BitReader;
#[doc = "Field `reg_gpio_27_int_clr` writer - "]
pub type RegGpio27IntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `gpio_27_int_stat` reader - "]
pub type Gpio27IntStatR = crate::BitReader;
#[doc = "Field `reg_gpio_27_int_mask` reader - "]
pub type RegGpio27IntMaskR = crate::BitReader;
#[doc = "Field `reg_gpio_27_int_mask` writer - "]
pub type RegGpio27IntMaskW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_27_o` reader - "]
pub type RegGpio27OR = crate::BitReader;
#[doc = "Field `reg_gpio_27_o` writer - "]
pub type RegGpio27OW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_27_set` reader - "]
pub type RegGpio27SetR = crate::BitReader;
#[doc = "Field `reg_gpio_27_set` writer - "]
pub type RegGpio27SetW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_27_clr` reader - "]
pub type RegGpio27ClrR = crate::BitReader;
#[doc = "Field `reg_gpio_27_clr` writer - "]
pub type RegGpio27ClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_27_i` reader - "]
pub type RegGpio27IR = crate::BitReader;
#[doc = "Field `reg_gpio_27_mode` reader - "]
pub type RegGpio27ModeR = crate::FieldReader;
#[doc = "Field `reg_gpio_27_mode` writer - "]
pub type RegGpio27ModeW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_27_ie(&self) -> RegGpio27IeR {
        RegGpio27IeR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_27_smt(&self) -> RegGpio27SmtR {
        RegGpio27SmtR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_27_drv(&self) -> RegGpio27DrvR {
        RegGpio27DrvR::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_27_pu(&self) -> RegGpio27PuR {
        RegGpio27PuR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_27_pd(&self) -> RegGpio27PdR {
        RegGpio27PdR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn reg_gpio_27_oe(&self) -> RegGpio27OeR {
        RegGpio27OeR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn reg_gpio_27_func_sel(&self) -> RegGpio27FuncSelR {
        RegGpio27FuncSelR::new(((self.bits >> 8) & 0x1f) as u8)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn reg_gpio_27_int_mode_set(&self) -> RegGpio27IntModeSetR {
        RegGpio27IntModeSetR::new(((self.bits >> 16) & 0x0f) as u8)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn reg_gpio_27_int_clr(&self) -> RegGpio27IntClrR {
        RegGpio27IntClrR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn gpio_27_int_stat(&self) -> Gpio27IntStatR {
        Gpio27IntStatR::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn reg_gpio_27_int_mask(&self) -> RegGpio27IntMaskR {
        RegGpio27IntMaskR::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn reg_gpio_27_o(&self) -> RegGpio27OR {
        RegGpio27OR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn reg_gpio_27_set(&self) -> RegGpio27SetR {
        RegGpio27SetR::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn reg_gpio_27_clr(&self) -> RegGpio27ClrR {
        RegGpio27ClrR::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn reg_gpio_27_i(&self) -> RegGpio27IR {
        RegGpio27IR::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bits 30:31"]
    #[inline(always)]
    pub fn reg_gpio_27_mode(&self) -> RegGpio27ModeR {
        RegGpio27ModeR::new(((self.bits >> 30) & 3) as u8)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_27_ie(&mut self) -> RegGpio27IeW<'_, GpioCfg27Spec> {
        RegGpio27IeW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_27_smt(&mut self) -> RegGpio27SmtW<'_, GpioCfg27Spec> {
        RegGpio27SmtW::new(self, 1)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_27_drv(&mut self) -> RegGpio27DrvW<'_, GpioCfg27Spec> {
        RegGpio27DrvW::new(self, 2)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_27_pu(&mut self) -> RegGpio27PuW<'_, GpioCfg27Spec> {
        RegGpio27PuW::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_27_pd(&mut self) -> RegGpio27PdW<'_, GpioCfg27Spec> {
        RegGpio27PdW::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn reg_gpio_27_oe(&mut self) -> RegGpio27OeW<'_, GpioCfg27Spec> {
        RegGpio27OeW::new(self, 6)
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn reg_gpio_27_func_sel(&mut self) -> RegGpio27FuncSelW<'_, GpioCfg27Spec> {
        RegGpio27FuncSelW::new(self, 8)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn reg_gpio_27_int_mode_set(&mut self) -> RegGpio27IntModeSetW<'_, GpioCfg27Spec> {
        RegGpio27IntModeSetW::new(self, 16)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn reg_gpio_27_int_clr(&mut self) -> RegGpio27IntClrW<'_, GpioCfg27Spec> {
        RegGpio27IntClrW::new(self, 20)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn reg_gpio_27_int_mask(&mut self) -> RegGpio27IntMaskW<'_, GpioCfg27Spec> {
        RegGpio27IntMaskW::new(self, 22)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn reg_gpio_27_o(&mut self) -> RegGpio27OW<'_, GpioCfg27Spec> {
        RegGpio27OW::new(self, 24)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn reg_gpio_27_set(&mut self) -> RegGpio27SetW<'_, GpioCfg27Spec> {
        RegGpio27SetW::new(self, 25)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn reg_gpio_27_clr(&mut self) -> RegGpio27ClrW<'_, GpioCfg27Spec> {
        RegGpio27ClrW::new(self, 26)
    }
    #[doc = "Bits 30:31"]
    #[inline(always)]
    pub fn reg_gpio_27_mode(&mut self) -> RegGpio27ModeW<'_, GpioCfg27Spec> {
        RegGpio27ModeW::new(self, 30)
    }
}
#[doc = "gpio_cfg27 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg27::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg27::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpioCfg27Spec;
impl crate::RegisterSpec for GpioCfg27Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpio_cfg27::R`](R) reader structure"]
impl crate::Readable for GpioCfg27Spec {}
#[doc = "`write(|w| ..)` method takes [`gpio_cfg27::W`](W) writer structure"]
impl crate::Writable for GpioCfg27Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpio_cfg27 to value 0x0040_0b02"]
impl crate::Resettable for GpioCfg27Spec {
    const RESET_VALUE: u32 = 0x0040_0b02;
}
