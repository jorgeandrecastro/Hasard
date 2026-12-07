#[doc = "Register `gpio_cfg29` reader"]
pub type R = crate::R<GpioCfg29Spec>;
#[doc = "Register `gpio_cfg29` writer"]
pub type W = crate::W<GpioCfg29Spec>;
#[doc = "Field `reg_gpio_29_ie` reader - "]
pub type RegGpio29IeR = crate::BitReader;
#[doc = "Field `reg_gpio_29_ie` writer - "]
pub type RegGpio29IeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_29_smt` reader - "]
pub type RegGpio29SmtR = crate::BitReader;
#[doc = "Field `reg_gpio_29_smt` writer - "]
pub type RegGpio29SmtW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_29_drv` reader - "]
pub type RegGpio29DrvR = crate::FieldReader;
#[doc = "Field `reg_gpio_29_drv` writer - "]
pub type RegGpio29DrvW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `reg_gpio_29_pu` reader - "]
pub type RegGpio29PuR = crate::BitReader;
#[doc = "Field `reg_gpio_29_pu` writer - "]
pub type RegGpio29PuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_29_pd` reader - "]
pub type RegGpio29PdR = crate::BitReader;
#[doc = "Field `reg_gpio_29_pd` writer - "]
pub type RegGpio29PdW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_29_oe` reader - "]
pub type RegGpio29OeR = crate::BitReader;
#[doc = "Field `reg_gpio_29_oe` writer - "]
pub type RegGpio29OeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_29_func_sel` reader - "]
pub type RegGpio29FuncSelR = crate::FieldReader;
#[doc = "Field `reg_gpio_29_func_sel` writer - "]
pub type RegGpio29FuncSelW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Field `reg_gpio_29_int_mode_set` reader - "]
pub type RegGpio29IntModeSetR = crate::FieldReader;
#[doc = "Field `reg_gpio_29_int_mode_set` writer - "]
pub type RegGpio29IntModeSetW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `reg_gpio_29_int_clr` reader - "]
pub type RegGpio29IntClrR = crate::BitReader;
#[doc = "Field `reg_gpio_29_int_clr` writer - "]
pub type RegGpio29IntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `gpio_29_int_stat` reader - "]
pub type Gpio29IntStatR = crate::BitReader;
#[doc = "Field `reg_gpio_29_int_mask` reader - "]
pub type RegGpio29IntMaskR = crate::BitReader;
#[doc = "Field `reg_gpio_29_int_mask` writer - "]
pub type RegGpio29IntMaskW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_29_o` reader - "]
pub type RegGpio29OR = crate::BitReader;
#[doc = "Field `reg_gpio_29_o` writer - "]
pub type RegGpio29OW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_29_set` reader - "]
pub type RegGpio29SetR = crate::BitReader;
#[doc = "Field `reg_gpio_29_set` writer - "]
pub type RegGpio29SetW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_29_clr` reader - "]
pub type RegGpio29ClrR = crate::BitReader;
#[doc = "Field `reg_gpio_29_clr` writer - "]
pub type RegGpio29ClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_29_i` reader - "]
pub type RegGpio29IR = crate::BitReader;
#[doc = "Field `reg_gpio_29_mode` reader - "]
pub type RegGpio29ModeR = crate::FieldReader;
#[doc = "Field `reg_gpio_29_mode` writer - "]
pub type RegGpio29ModeW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_29_ie(&self) -> RegGpio29IeR {
        RegGpio29IeR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_29_smt(&self) -> RegGpio29SmtR {
        RegGpio29SmtR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_29_drv(&self) -> RegGpio29DrvR {
        RegGpio29DrvR::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_29_pu(&self) -> RegGpio29PuR {
        RegGpio29PuR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_29_pd(&self) -> RegGpio29PdR {
        RegGpio29PdR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn reg_gpio_29_oe(&self) -> RegGpio29OeR {
        RegGpio29OeR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn reg_gpio_29_func_sel(&self) -> RegGpio29FuncSelR {
        RegGpio29FuncSelR::new(((self.bits >> 8) & 0x1f) as u8)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn reg_gpio_29_int_mode_set(&self) -> RegGpio29IntModeSetR {
        RegGpio29IntModeSetR::new(((self.bits >> 16) & 0x0f) as u8)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn reg_gpio_29_int_clr(&self) -> RegGpio29IntClrR {
        RegGpio29IntClrR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn gpio_29_int_stat(&self) -> Gpio29IntStatR {
        Gpio29IntStatR::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn reg_gpio_29_int_mask(&self) -> RegGpio29IntMaskR {
        RegGpio29IntMaskR::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn reg_gpio_29_o(&self) -> RegGpio29OR {
        RegGpio29OR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn reg_gpio_29_set(&self) -> RegGpio29SetR {
        RegGpio29SetR::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn reg_gpio_29_clr(&self) -> RegGpio29ClrR {
        RegGpio29ClrR::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn reg_gpio_29_i(&self) -> RegGpio29IR {
        RegGpio29IR::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bits 30:31"]
    #[inline(always)]
    pub fn reg_gpio_29_mode(&self) -> RegGpio29ModeR {
        RegGpio29ModeR::new(((self.bits >> 30) & 3) as u8)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_29_ie(&mut self) -> RegGpio29IeW<'_, GpioCfg29Spec> {
        RegGpio29IeW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_29_smt(&mut self) -> RegGpio29SmtW<'_, GpioCfg29Spec> {
        RegGpio29SmtW::new(self, 1)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_29_drv(&mut self) -> RegGpio29DrvW<'_, GpioCfg29Spec> {
        RegGpio29DrvW::new(self, 2)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_29_pu(&mut self) -> RegGpio29PuW<'_, GpioCfg29Spec> {
        RegGpio29PuW::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_29_pd(&mut self) -> RegGpio29PdW<'_, GpioCfg29Spec> {
        RegGpio29PdW::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn reg_gpio_29_oe(&mut self) -> RegGpio29OeW<'_, GpioCfg29Spec> {
        RegGpio29OeW::new(self, 6)
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn reg_gpio_29_func_sel(&mut self) -> RegGpio29FuncSelW<'_, GpioCfg29Spec> {
        RegGpio29FuncSelW::new(self, 8)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn reg_gpio_29_int_mode_set(&mut self) -> RegGpio29IntModeSetW<'_, GpioCfg29Spec> {
        RegGpio29IntModeSetW::new(self, 16)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn reg_gpio_29_int_clr(&mut self) -> RegGpio29IntClrW<'_, GpioCfg29Spec> {
        RegGpio29IntClrW::new(self, 20)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn reg_gpio_29_int_mask(&mut self) -> RegGpio29IntMaskW<'_, GpioCfg29Spec> {
        RegGpio29IntMaskW::new(self, 22)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn reg_gpio_29_o(&mut self) -> RegGpio29OW<'_, GpioCfg29Spec> {
        RegGpio29OW::new(self, 24)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn reg_gpio_29_set(&mut self) -> RegGpio29SetW<'_, GpioCfg29Spec> {
        RegGpio29SetW::new(self, 25)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn reg_gpio_29_clr(&mut self) -> RegGpio29ClrW<'_, GpioCfg29Spec> {
        RegGpio29ClrW::new(self, 26)
    }
    #[doc = "Bits 30:31"]
    #[inline(always)]
    pub fn reg_gpio_29_mode(&mut self) -> RegGpio29ModeW<'_, GpioCfg29Spec> {
        RegGpio29ModeW::new(self, 30)
    }
}
#[doc = "gpio_cfg29 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg29::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg29::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpioCfg29Spec;
impl crate::RegisterSpec for GpioCfg29Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpio_cfg29::R`](R) reader structure"]
impl crate::Readable for GpioCfg29Spec {}
#[doc = "`write(|w| ..)` method takes [`gpio_cfg29::W`](W) writer structure"]
impl crate::Writable for GpioCfg29Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpio_cfg29 to value 0x0040_0b02"]
impl crate::Resettable for GpioCfg29Spec {
    const RESET_VALUE: u32 = 0x0040_0b02;
}
