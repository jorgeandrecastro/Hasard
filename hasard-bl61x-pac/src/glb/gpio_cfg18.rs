#[doc = "Register `gpio_cfg18` reader"]
pub type R = crate::R<GpioCfg18Spec>;
#[doc = "Register `gpio_cfg18` writer"]
pub type W = crate::W<GpioCfg18Spec>;
#[doc = "Field `reg_gpio_18_ie` reader - "]
pub type RegGpio18IeR = crate::BitReader;
#[doc = "Field `reg_gpio_18_ie` writer - "]
pub type RegGpio18IeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_18_smt` reader - "]
pub type RegGpio18SmtR = crate::BitReader;
#[doc = "Field `reg_gpio_18_smt` writer - "]
pub type RegGpio18SmtW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_18_drv` reader - "]
pub type RegGpio18DrvR = crate::FieldReader;
#[doc = "Field `reg_gpio_18_drv` writer - "]
pub type RegGpio18DrvW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `reg_gpio_18_pu` reader - "]
pub type RegGpio18PuR = crate::BitReader;
#[doc = "Field `reg_gpio_18_pu` writer - "]
pub type RegGpio18PuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_18_pd` reader - "]
pub type RegGpio18PdR = crate::BitReader;
#[doc = "Field `reg_gpio_18_pd` writer - "]
pub type RegGpio18PdW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_18_oe` reader - "]
pub type RegGpio18OeR = crate::BitReader;
#[doc = "Field `reg_gpio_18_oe` writer - "]
pub type RegGpio18OeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_18_func_sel` reader - "]
pub type RegGpio18FuncSelR = crate::FieldReader;
#[doc = "Field `reg_gpio_18_func_sel` writer - "]
pub type RegGpio18FuncSelW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Field `reg_gpio_18_int_mode_set` reader - "]
pub type RegGpio18IntModeSetR = crate::FieldReader;
#[doc = "Field `reg_gpio_18_int_mode_set` writer - "]
pub type RegGpio18IntModeSetW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `reg_gpio_18_int_clr` reader - "]
pub type RegGpio18IntClrR = crate::BitReader;
#[doc = "Field `reg_gpio_18_int_clr` writer - "]
pub type RegGpio18IntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `gpio_18_int_stat` reader - "]
pub type Gpio18IntStatR = crate::BitReader;
#[doc = "Field `reg_gpio_18_int_mask` reader - "]
pub type RegGpio18IntMaskR = crate::BitReader;
#[doc = "Field `reg_gpio_18_int_mask` writer - "]
pub type RegGpio18IntMaskW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_18_o` reader - "]
pub type RegGpio18OR = crate::BitReader;
#[doc = "Field `reg_gpio_18_o` writer - "]
pub type RegGpio18OW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_18_set` reader - "]
pub type RegGpio18SetR = crate::BitReader;
#[doc = "Field `reg_gpio_18_set` writer - "]
pub type RegGpio18SetW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_18_clr` reader - "]
pub type RegGpio18ClrR = crate::BitReader;
#[doc = "Field `reg_gpio_18_clr` writer - "]
pub type RegGpio18ClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_18_i` reader - "]
pub type RegGpio18IR = crate::BitReader;
#[doc = "Field `reg_gpio_18_mode` reader - "]
pub type RegGpio18ModeR = crate::FieldReader;
#[doc = "Field `reg_gpio_18_mode` writer - "]
pub type RegGpio18ModeW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_18_ie(&self) -> RegGpio18IeR {
        RegGpio18IeR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_18_smt(&self) -> RegGpio18SmtR {
        RegGpio18SmtR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_18_drv(&self) -> RegGpio18DrvR {
        RegGpio18DrvR::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_18_pu(&self) -> RegGpio18PuR {
        RegGpio18PuR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_18_pd(&self) -> RegGpio18PdR {
        RegGpio18PdR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn reg_gpio_18_oe(&self) -> RegGpio18OeR {
        RegGpio18OeR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn reg_gpio_18_func_sel(&self) -> RegGpio18FuncSelR {
        RegGpio18FuncSelR::new(((self.bits >> 8) & 0x1f) as u8)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn reg_gpio_18_int_mode_set(&self) -> RegGpio18IntModeSetR {
        RegGpio18IntModeSetR::new(((self.bits >> 16) & 0x0f) as u8)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn reg_gpio_18_int_clr(&self) -> RegGpio18IntClrR {
        RegGpio18IntClrR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn gpio_18_int_stat(&self) -> Gpio18IntStatR {
        Gpio18IntStatR::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn reg_gpio_18_int_mask(&self) -> RegGpio18IntMaskR {
        RegGpio18IntMaskR::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn reg_gpio_18_o(&self) -> RegGpio18OR {
        RegGpio18OR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn reg_gpio_18_set(&self) -> RegGpio18SetR {
        RegGpio18SetR::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn reg_gpio_18_clr(&self) -> RegGpio18ClrR {
        RegGpio18ClrR::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn reg_gpio_18_i(&self) -> RegGpio18IR {
        RegGpio18IR::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bits 30:31"]
    #[inline(always)]
    pub fn reg_gpio_18_mode(&self) -> RegGpio18ModeR {
        RegGpio18ModeR::new(((self.bits >> 30) & 3) as u8)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_18_ie(&mut self) -> RegGpio18IeW<'_, GpioCfg18Spec> {
        RegGpio18IeW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_18_smt(&mut self) -> RegGpio18SmtW<'_, GpioCfg18Spec> {
        RegGpio18SmtW::new(self, 1)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_18_drv(&mut self) -> RegGpio18DrvW<'_, GpioCfg18Spec> {
        RegGpio18DrvW::new(self, 2)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_18_pu(&mut self) -> RegGpio18PuW<'_, GpioCfg18Spec> {
        RegGpio18PuW::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_18_pd(&mut self) -> RegGpio18PdW<'_, GpioCfg18Spec> {
        RegGpio18PdW::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn reg_gpio_18_oe(&mut self) -> RegGpio18OeW<'_, GpioCfg18Spec> {
        RegGpio18OeW::new(self, 6)
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn reg_gpio_18_func_sel(&mut self) -> RegGpio18FuncSelW<'_, GpioCfg18Spec> {
        RegGpio18FuncSelW::new(self, 8)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn reg_gpio_18_int_mode_set(&mut self) -> RegGpio18IntModeSetW<'_, GpioCfg18Spec> {
        RegGpio18IntModeSetW::new(self, 16)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn reg_gpio_18_int_clr(&mut self) -> RegGpio18IntClrW<'_, GpioCfg18Spec> {
        RegGpio18IntClrW::new(self, 20)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn reg_gpio_18_int_mask(&mut self) -> RegGpio18IntMaskW<'_, GpioCfg18Spec> {
        RegGpio18IntMaskW::new(self, 22)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn reg_gpio_18_o(&mut self) -> RegGpio18OW<'_, GpioCfg18Spec> {
        RegGpio18OW::new(self, 24)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn reg_gpio_18_set(&mut self) -> RegGpio18SetW<'_, GpioCfg18Spec> {
        RegGpio18SetW::new(self, 25)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn reg_gpio_18_clr(&mut self) -> RegGpio18ClrW<'_, GpioCfg18Spec> {
        RegGpio18ClrW::new(self, 26)
    }
    #[doc = "Bits 30:31"]
    #[inline(always)]
    pub fn reg_gpio_18_mode(&mut self) -> RegGpio18ModeW<'_, GpioCfg18Spec> {
        RegGpio18ModeW::new(self, 30)
    }
}
#[doc = "gpio_cfg18 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg18::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg18::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpioCfg18Spec;
impl crate::RegisterSpec for GpioCfg18Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpio_cfg18::R`](R) reader structure"]
impl crate::Readable for GpioCfg18Spec {}
#[doc = "`write(|w| ..)` method takes [`gpio_cfg18::W`](W) writer structure"]
impl crate::Writable for GpioCfg18Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpio_cfg18 to value 0x0040_0b02"]
impl crate::Resettable for GpioCfg18Spec {
    const RESET_VALUE: u32 = 0x0040_0b02;
}
