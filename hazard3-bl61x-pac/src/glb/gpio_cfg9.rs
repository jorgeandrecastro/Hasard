#[doc = "Register `gpio_cfg9` reader"]
pub type R = crate::R<GpioCfg9Spec>;
#[doc = "Register `gpio_cfg9` writer"]
pub type W = crate::W<GpioCfg9Spec>;
#[doc = "Field `reg_gpio_9_ie` reader - "]
pub type RegGpio9IeR = crate::BitReader;
#[doc = "Field `reg_gpio_9_ie` writer - "]
pub type RegGpio9IeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_9_smt` reader - "]
pub type RegGpio9SmtR = crate::BitReader;
#[doc = "Field `reg_gpio_9_smt` writer - "]
pub type RegGpio9SmtW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_9_drv` reader - "]
pub type RegGpio9DrvR = crate::FieldReader;
#[doc = "Field `reg_gpio_9_drv` writer - "]
pub type RegGpio9DrvW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `reg_gpio_9_pu` reader - "]
pub type RegGpio9PuR = crate::BitReader;
#[doc = "Field `reg_gpio_9_pu` writer - "]
pub type RegGpio9PuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_9_pd` reader - "]
pub type RegGpio9PdR = crate::BitReader;
#[doc = "Field `reg_gpio_9_pd` writer - "]
pub type RegGpio9PdW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_9_oe` reader - "]
pub type RegGpio9OeR = crate::BitReader;
#[doc = "Field `reg_gpio_9_oe` writer - "]
pub type RegGpio9OeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_9_func_sel` reader - "]
pub type RegGpio9FuncSelR = crate::FieldReader;
#[doc = "Field `reg_gpio_9_func_sel` writer - "]
pub type RegGpio9FuncSelW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Field `reg_gpio_9_int_mode_set` reader - "]
pub type RegGpio9IntModeSetR = crate::FieldReader;
#[doc = "Field `reg_gpio_9_int_mode_set` writer - "]
pub type RegGpio9IntModeSetW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `reg_gpio_9_int_clr` reader - "]
pub type RegGpio9IntClrR = crate::BitReader;
#[doc = "Field `reg_gpio_9_int_clr` writer - "]
pub type RegGpio9IntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `gpio_9_int_stat` reader - "]
pub type Gpio9IntStatR = crate::BitReader;
#[doc = "Field `reg_gpio_9_int_mask` reader - "]
pub type RegGpio9IntMaskR = crate::BitReader;
#[doc = "Field `reg_gpio_9_int_mask` writer - "]
pub type RegGpio9IntMaskW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_9_o` reader - "]
pub type RegGpio9OR = crate::BitReader;
#[doc = "Field `reg_gpio_9_o` writer - "]
pub type RegGpio9OW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_9_set` reader - "]
pub type RegGpio9SetR = crate::BitReader;
#[doc = "Field `reg_gpio_9_set` writer - "]
pub type RegGpio9SetW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_9_clr` reader - "]
pub type RegGpio9ClrR = crate::BitReader;
#[doc = "Field `reg_gpio_9_clr` writer - "]
pub type RegGpio9ClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_9_i` reader - "]
pub type RegGpio9IR = crate::BitReader;
#[doc = "Field `reg_gpio_9_mode` reader - "]
pub type RegGpio9ModeR = crate::FieldReader;
#[doc = "Field `reg_gpio_9_mode` writer - "]
pub type RegGpio9ModeW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_9_ie(&self) -> RegGpio9IeR {
        RegGpio9IeR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_9_smt(&self) -> RegGpio9SmtR {
        RegGpio9SmtR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_9_drv(&self) -> RegGpio9DrvR {
        RegGpio9DrvR::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_9_pu(&self) -> RegGpio9PuR {
        RegGpio9PuR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_9_pd(&self) -> RegGpio9PdR {
        RegGpio9PdR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn reg_gpio_9_oe(&self) -> RegGpio9OeR {
        RegGpio9OeR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn reg_gpio_9_func_sel(&self) -> RegGpio9FuncSelR {
        RegGpio9FuncSelR::new(((self.bits >> 8) & 0x1f) as u8)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn reg_gpio_9_int_mode_set(&self) -> RegGpio9IntModeSetR {
        RegGpio9IntModeSetR::new(((self.bits >> 16) & 0x0f) as u8)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn reg_gpio_9_int_clr(&self) -> RegGpio9IntClrR {
        RegGpio9IntClrR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn gpio_9_int_stat(&self) -> Gpio9IntStatR {
        Gpio9IntStatR::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn reg_gpio_9_int_mask(&self) -> RegGpio9IntMaskR {
        RegGpio9IntMaskR::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn reg_gpio_9_o(&self) -> RegGpio9OR {
        RegGpio9OR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn reg_gpio_9_set(&self) -> RegGpio9SetR {
        RegGpio9SetR::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn reg_gpio_9_clr(&self) -> RegGpio9ClrR {
        RegGpio9ClrR::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn reg_gpio_9_i(&self) -> RegGpio9IR {
        RegGpio9IR::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bits 30:31"]
    #[inline(always)]
    pub fn reg_gpio_9_mode(&self) -> RegGpio9ModeR {
        RegGpio9ModeR::new(((self.bits >> 30) & 3) as u8)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_9_ie(&mut self) -> RegGpio9IeW<'_, GpioCfg9Spec> {
        RegGpio9IeW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_9_smt(&mut self) -> RegGpio9SmtW<'_, GpioCfg9Spec> {
        RegGpio9SmtW::new(self, 1)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_9_drv(&mut self) -> RegGpio9DrvW<'_, GpioCfg9Spec> {
        RegGpio9DrvW::new(self, 2)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_9_pu(&mut self) -> RegGpio9PuW<'_, GpioCfg9Spec> {
        RegGpio9PuW::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_9_pd(&mut self) -> RegGpio9PdW<'_, GpioCfg9Spec> {
        RegGpio9PdW::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn reg_gpio_9_oe(&mut self) -> RegGpio9OeW<'_, GpioCfg9Spec> {
        RegGpio9OeW::new(self, 6)
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn reg_gpio_9_func_sel(&mut self) -> RegGpio9FuncSelW<'_, GpioCfg9Spec> {
        RegGpio9FuncSelW::new(self, 8)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn reg_gpio_9_int_mode_set(&mut self) -> RegGpio9IntModeSetW<'_, GpioCfg9Spec> {
        RegGpio9IntModeSetW::new(self, 16)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn reg_gpio_9_int_clr(&mut self) -> RegGpio9IntClrW<'_, GpioCfg9Spec> {
        RegGpio9IntClrW::new(self, 20)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn reg_gpio_9_int_mask(&mut self) -> RegGpio9IntMaskW<'_, GpioCfg9Spec> {
        RegGpio9IntMaskW::new(self, 22)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn reg_gpio_9_o(&mut self) -> RegGpio9OW<'_, GpioCfg9Spec> {
        RegGpio9OW::new(self, 24)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn reg_gpio_9_set(&mut self) -> RegGpio9SetW<'_, GpioCfg9Spec> {
        RegGpio9SetW::new(self, 25)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn reg_gpio_9_clr(&mut self) -> RegGpio9ClrW<'_, GpioCfg9Spec> {
        RegGpio9ClrW::new(self, 26)
    }
    #[doc = "Bits 30:31"]
    #[inline(always)]
    pub fn reg_gpio_9_mode(&mut self) -> RegGpio9ModeW<'_, GpioCfg9Spec> {
        RegGpio9ModeW::new(self, 30)
    }
}
#[doc = "gpio_cfg9 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg9::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg9::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpioCfg9Spec;
impl crate::RegisterSpec for GpioCfg9Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpio_cfg9::R`](R) reader structure"]
impl crate::Readable for GpioCfg9Spec {}
#[doc = "`write(|w| ..)` method takes [`gpio_cfg9::W`](W) writer structure"]
impl crate::Writable for GpioCfg9Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpio_cfg9 to value 0x0040_0b02"]
impl crate::Resettable for GpioCfg9Spec {
    const RESET_VALUE: u32 = 0x0040_0b02;
}
