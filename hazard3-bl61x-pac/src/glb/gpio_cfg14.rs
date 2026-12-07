#[doc = "Register `gpio_cfg14` reader"]
pub type R = crate::R<GpioCfg14Spec>;
#[doc = "Register `gpio_cfg14` writer"]
pub type W = crate::W<GpioCfg14Spec>;
#[doc = "Field `reg_gpio_14_ie` reader - "]
pub type RegGpio14IeR = crate::BitReader;
#[doc = "Field `reg_gpio_14_ie` writer - "]
pub type RegGpio14IeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_14_smt` reader - "]
pub type RegGpio14SmtR = crate::BitReader;
#[doc = "Field `reg_gpio_14_smt` writer - "]
pub type RegGpio14SmtW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_14_drv` reader - "]
pub type RegGpio14DrvR = crate::FieldReader;
#[doc = "Field `reg_gpio_14_drv` writer - "]
pub type RegGpio14DrvW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `reg_gpio_14_pu` reader - "]
pub type RegGpio14PuR = crate::BitReader;
#[doc = "Field `reg_gpio_14_pu` writer - "]
pub type RegGpio14PuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_14_pd` reader - "]
pub type RegGpio14PdR = crate::BitReader;
#[doc = "Field `reg_gpio_14_pd` writer - "]
pub type RegGpio14PdW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_14_oe` reader - "]
pub type RegGpio14OeR = crate::BitReader;
#[doc = "Field `reg_gpio_14_oe` writer - "]
pub type RegGpio14OeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_14_func_sel` reader - "]
pub type RegGpio14FuncSelR = crate::FieldReader;
#[doc = "Field `reg_gpio_14_func_sel` writer - "]
pub type RegGpio14FuncSelW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Field `reg_gpio_14_int_mode_set` reader - "]
pub type RegGpio14IntModeSetR = crate::FieldReader;
#[doc = "Field `reg_gpio_14_int_mode_set` writer - "]
pub type RegGpio14IntModeSetW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `reg_gpio_14_int_clr` reader - "]
pub type RegGpio14IntClrR = crate::BitReader;
#[doc = "Field `reg_gpio_14_int_clr` writer - "]
pub type RegGpio14IntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `gpio_14_int_stat` reader - "]
pub type Gpio14IntStatR = crate::BitReader;
#[doc = "Field `reg_gpio_14_int_mask` reader - "]
pub type RegGpio14IntMaskR = crate::BitReader;
#[doc = "Field `reg_gpio_14_int_mask` writer - "]
pub type RegGpio14IntMaskW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_14_o` reader - "]
pub type RegGpio14OR = crate::BitReader;
#[doc = "Field `reg_gpio_14_o` writer - "]
pub type RegGpio14OW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_14_set` reader - "]
pub type RegGpio14SetR = crate::BitReader;
#[doc = "Field `reg_gpio_14_set` writer - "]
pub type RegGpio14SetW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_14_clr` reader - "]
pub type RegGpio14ClrR = crate::BitReader;
#[doc = "Field `reg_gpio_14_clr` writer - "]
pub type RegGpio14ClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_14_i` reader - "]
pub type RegGpio14IR = crate::BitReader;
#[doc = "Field `reg_gpio_14_mode` reader - "]
pub type RegGpio14ModeR = crate::FieldReader;
#[doc = "Field `reg_gpio_14_mode` writer - "]
pub type RegGpio14ModeW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_14_ie(&self) -> RegGpio14IeR {
        RegGpio14IeR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_14_smt(&self) -> RegGpio14SmtR {
        RegGpio14SmtR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_14_drv(&self) -> RegGpio14DrvR {
        RegGpio14DrvR::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_14_pu(&self) -> RegGpio14PuR {
        RegGpio14PuR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_14_pd(&self) -> RegGpio14PdR {
        RegGpio14PdR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn reg_gpio_14_oe(&self) -> RegGpio14OeR {
        RegGpio14OeR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn reg_gpio_14_func_sel(&self) -> RegGpio14FuncSelR {
        RegGpio14FuncSelR::new(((self.bits >> 8) & 0x1f) as u8)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn reg_gpio_14_int_mode_set(&self) -> RegGpio14IntModeSetR {
        RegGpio14IntModeSetR::new(((self.bits >> 16) & 0x0f) as u8)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn reg_gpio_14_int_clr(&self) -> RegGpio14IntClrR {
        RegGpio14IntClrR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn gpio_14_int_stat(&self) -> Gpio14IntStatR {
        Gpio14IntStatR::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn reg_gpio_14_int_mask(&self) -> RegGpio14IntMaskR {
        RegGpio14IntMaskR::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn reg_gpio_14_o(&self) -> RegGpio14OR {
        RegGpio14OR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn reg_gpio_14_set(&self) -> RegGpio14SetR {
        RegGpio14SetR::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn reg_gpio_14_clr(&self) -> RegGpio14ClrR {
        RegGpio14ClrR::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn reg_gpio_14_i(&self) -> RegGpio14IR {
        RegGpio14IR::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bits 30:31"]
    #[inline(always)]
    pub fn reg_gpio_14_mode(&self) -> RegGpio14ModeR {
        RegGpio14ModeR::new(((self.bits >> 30) & 3) as u8)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_14_ie(&mut self) -> RegGpio14IeW<'_, GpioCfg14Spec> {
        RegGpio14IeW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_14_smt(&mut self) -> RegGpio14SmtW<'_, GpioCfg14Spec> {
        RegGpio14SmtW::new(self, 1)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_14_drv(&mut self) -> RegGpio14DrvW<'_, GpioCfg14Spec> {
        RegGpio14DrvW::new(self, 2)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_14_pu(&mut self) -> RegGpio14PuW<'_, GpioCfg14Spec> {
        RegGpio14PuW::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_14_pd(&mut self) -> RegGpio14PdW<'_, GpioCfg14Spec> {
        RegGpio14PdW::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn reg_gpio_14_oe(&mut self) -> RegGpio14OeW<'_, GpioCfg14Spec> {
        RegGpio14OeW::new(self, 6)
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn reg_gpio_14_func_sel(&mut self) -> RegGpio14FuncSelW<'_, GpioCfg14Spec> {
        RegGpio14FuncSelW::new(self, 8)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn reg_gpio_14_int_mode_set(&mut self) -> RegGpio14IntModeSetW<'_, GpioCfg14Spec> {
        RegGpio14IntModeSetW::new(self, 16)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn reg_gpio_14_int_clr(&mut self) -> RegGpio14IntClrW<'_, GpioCfg14Spec> {
        RegGpio14IntClrW::new(self, 20)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn reg_gpio_14_int_mask(&mut self) -> RegGpio14IntMaskW<'_, GpioCfg14Spec> {
        RegGpio14IntMaskW::new(self, 22)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn reg_gpio_14_o(&mut self) -> RegGpio14OW<'_, GpioCfg14Spec> {
        RegGpio14OW::new(self, 24)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn reg_gpio_14_set(&mut self) -> RegGpio14SetW<'_, GpioCfg14Spec> {
        RegGpio14SetW::new(self, 25)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn reg_gpio_14_clr(&mut self) -> RegGpio14ClrW<'_, GpioCfg14Spec> {
        RegGpio14ClrW::new(self, 26)
    }
    #[doc = "Bits 30:31"]
    #[inline(always)]
    pub fn reg_gpio_14_mode(&mut self) -> RegGpio14ModeW<'_, GpioCfg14Spec> {
        RegGpio14ModeW::new(self, 30)
    }
}
#[doc = "gpio_cfg14 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg14::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg14::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpioCfg14Spec;
impl crate::RegisterSpec for GpioCfg14Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpio_cfg14::R`](R) reader structure"]
impl crate::Readable for GpioCfg14Spec {}
#[doc = "`write(|w| ..)` method takes [`gpio_cfg14::W`](W) writer structure"]
impl crate::Writable for GpioCfg14Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpio_cfg14 to value 0x0040_0b02"]
impl crate::Resettable for GpioCfg14Spec {
    const RESET_VALUE: u32 = 0x0040_0b02;
}
