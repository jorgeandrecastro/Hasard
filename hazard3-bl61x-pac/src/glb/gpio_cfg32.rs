#[doc = "Register `gpio_cfg32` reader"]
pub type R = crate::R<GpioCfg32Spec>;
#[doc = "Register `gpio_cfg32` writer"]
pub type W = crate::W<GpioCfg32Spec>;
#[doc = "Field `reg_gpio_32_ie` reader - "]
pub type RegGpio32IeR = crate::BitReader;
#[doc = "Field `reg_gpio_32_ie` writer - "]
pub type RegGpio32IeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_32_smt` reader - "]
pub type RegGpio32SmtR = crate::BitReader;
#[doc = "Field `reg_gpio_32_smt` writer - "]
pub type RegGpio32SmtW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_32_drv` reader - "]
pub type RegGpio32DrvR = crate::FieldReader;
#[doc = "Field `reg_gpio_32_drv` writer - "]
pub type RegGpio32DrvW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `reg_gpio_32_pu` reader - "]
pub type RegGpio32PuR = crate::BitReader;
#[doc = "Field `reg_gpio_32_pu` writer - "]
pub type RegGpio32PuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_32_pd` reader - "]
pub type RegGpio32PdR = crate::BitReader;
#[doc = "Field `reg_gpio_32_pd` writer - "]
pub type RegGpio32PdW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_32_oe` reader - "]
pub type RegGpio32OeR = crate::BitReader;
#[doc = "Field `reg_gpio_32_oe` writer - "]
pub type RegGpio32OeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_32_func_sel` reader - "]
pub type RegGpio32FuncSelR = crate::FieldReader;
#[doc = "Field `reg_gpio_32_func_sel` writer - "]
pub type RegGpio32FuncSelW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Field `reg_gpio_32_int_mode_set` reader - "]
pub type RegGpio32IntModeSetR = crate::FieldReader;
#[doc = "Field `reg_gpio_32_int_mode_set` writer - "]
pub type RegGpio32IntModeSetW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `reg_gpio_32_int_clr` reader - "]
pub type RegGpio32IntClrR = crate::BitReader;
#[doc = "Field `reg_gpio_32_int_clr` writer - "]
pub type RegGpio32IntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `gpio_32_int_stat` reader - "]
pub type Gpio32IntStatR = crate::BitReader;
#[doc = "Field `reg_gpio_32_int_mask` reader - "]
pub type RegGpio32IntMaskR = crate::BitReader;
#[doc = "Field `reg_gpio_32_int_mask` writer - "]
pub type RegGpio32IntMaskW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_32_o` reader - "]
pub type RegGpio32OR = crate::BitReader;
#[doc = "Field `reg_gpio_32_o` writer - "]
pub type RegGpio32OW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_32_set` reader - "]
pub type RegGpio32SetR = crate::BitReader;
#[doc = "Field `reg_gpio_32_set` writer - "]
pub type RegGpio32SetW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_32_clr` reader - "]
pub type RegGpio32ClrR = crate::BitReader;
#[doc = "Field `reg_gpio_32_clr` writer - "]
pub type RegGpio32ClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_32_i` reader - "]
pub type RegGpio32IR = crate::BitReader;
#[doc = "Field `reg_gpio_32_mode` reader - "]
pub type RegGpio32ModeR = crate::FieldReader;
#[doc = "Field `reg_gpio_32_mode` writer - "]
pub type RegGpio32ModeW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_32_ie(&self) -> RegGpio32IeR {
        RegGpio32IeR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_32_smt(&self) -> RegGpio32SmtR {
        RegGpio32SmtR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_32_drv(&self) -> RegGpio32DrvR {
        RegGpio32DrvR::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_32_pu(&self) -> RegGpio32PuR {
        RegGpio32PuR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_32_pd(&self) -> RegGpio32PdR {
        RegGpio32PdR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn reg_gpio_32_oe(&self) -> RegGpio32OeR {
        RegGpio32OeR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn reg_gpio_32_func_sel(&self) -> RegGpio32FuncSelR {
        RegGpio32FuncSelR::new(((self.bits >> 8) & 0x1f) as u8)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn reg_gpio_32_int_mode_set(&self) -> RegGpio32IntModeSetR {
        RegGpio32IntModeSetR::new(((self.bits >> 16) & 0x0f) as u8)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn reg_gpio_32_int_clr(&self) -> RegGpio32IntClrR {
        RegGpio32IntClrR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn gpio_32_int_stat(&self) -> Gpio32IntStatR {
        Gpio32IntStatR::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn reg_gpio_32_int_mask(&self) -> RegGpio32IntMaskR {
        RegGpio32IntMaskR::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn reg_gpio_32_o(&self) -> RegGpio32OR {
        RegGpio32OR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn reg_gpio_32_set(&self) -> RegGpio32SetR {
        RegGpio32SetR::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn reg_gpio_32_clr(&self) -> RegGpio32ClrR {
        RegGpio32ClrR::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn reg_gpio_32_i(&self) -> RegGpio32IR {
        RegGpio32IR::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bits 30:31"]
    #[inline(always)]
    pub fn reg_gpio_32_mode(&self) -> RegGpio32ModeR {
        RegGpio32ModeR::new(((self.bits >> 30) & 3) as u8)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_32_ie(&mut self) -> RegGpio32IeW<'_, GpioCfg32Spec> {
        RegGpio32IeW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_32_smt(&mut self) -> RegGpio32SmtW<'_, GpioCfg32Spec> {
        RegGpio32SmtW::new(self, 1)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_32_drv(&mut self) -> RegGpio32DrvW<'_, GpioCfg32Spec> {
        RegGpio32DrvW::new(self, 2)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_32_pu(&mut self) -> RegGpio32PuW<'_, GpioCfg32Spec> {
        RegGpio32PuW::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_32_pd(&mut self) -> RegGpio32PdW<'_, GpioCfg32Spec> {
        RegGpio32PdW::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn reg_gpio_32_oe(&mut self) -> RegGpio32OeW<'_, GpioCfg32Spec> {
        RegGpio32OeW::new(self, 6)
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn reg_gpio_32_func_sel(&mut self) -> RegGpio32FuncSelW<'_, GpioCfg32Spec> {
        RegGpio32FuncSelW::new(self, 8)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn reg_gpio_32_int_mode_set(&mut self) -> RegGpio32IntModeSetW<'_, GpioCfg32Spec> {
        RegGpio32IntModeSetW::new(self, 16)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn reg_gpio_32_int_clr(&mut self) -> RegGpio32IntClrW<'_, GpioCfg32Spec> {
        RegGpio32IntClrW::new(self, 20)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn reg_gpio_32_int_mask(&mut self) -> RegGpio32IntMaskW<'_, GpioCfg32Spec> {
        RegGpio32IntMaskW::new(self, 22)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn reg_gpio_32_o(&mut self) -> RegGpio32OW<'_, GpioCfg32Spec> {
        RegGpio32OW::new(self, 24)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn reg_gpio_32_set(&mut self) -> RegGpio32SetW<'_, GpioCfg32Spec> {
        RegGpio32SetW::new(self, 25)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn reg_gpio_32_clr(&mut self) -> RegGpio32ClrW<'_, GpioCfg32Spec> {
        RegGpio32ClrW::new(self, 26)
    }
    #[doc = "Bits 30:31"]
    #[inline(always)]
    pub fn reg_gpio_32_mode(&mut self) -> RegGpio32ModeW<'_, GpioCfg32Spec> {
        RegGpio32ModeW::new(self, 30)
    }
}
#[doc = "gpio_cfg32 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg32::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg32::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpioCfg32Spec;
impl crate::RegisterSpec for GpioCfg32Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpio_cfg32::R`](R) reader structure"]
impl crate::Readable for GpioCfg32Spec {}
#[doc = "`write(|w| ..)` method takes [`gpio_cfg32::W`](W) writer structure"]
impl crate::Writable for GpioCfg32Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpio_cfg32 to value 0x0040_0b02"]
impl crate::Resettable for GpioCfg32Spec {
    const RESET_VALUE: u32 = 0x0040_0b02;
}
