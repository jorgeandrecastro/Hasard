#[doc = "Register `gpio_cfg30` reader"]
pub type R = crate::R<GpioCfg30Spec>;
#[doc = "Register `gpio_cfg30` writer"]
pub type W = crate::W<GpioCfg30Spec>;
#[doc = "Field `reg_gpio_30_ie` reader - "]
pub type RegGpio30IeR = crate::BitReader;
#[doc = "Field `reg_gpio_30_ie` writer - "]
pub type RegGpio30IeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_30_smt` reader - "]
pub type RegGpio30SmtR = crate::BitReader;
#[doc = "Field `reg_gpio_30_smt` writer - "]
pub type RegGpio30SmtW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_30_drv` reader - "]
pub type RegGpio30DrvR = crate::FieldReader;
#[doc = "Field `reg_gpio_30_drv` writer - "]
pub type RegGpio30DrvW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `reg_gpio_30_pu` reader - "]
pub type RegGpio30PuR = crate::BitReader;
#[doc = "Field `reg_gpio_30_pu` writer - "]
pub type RegGpio30PuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_30_pd` reader - "]
pub type RegGpio30PdR = crate::BitReader;
#[doc = "Field `reg_gpio_30_pd` writer - "]
pub type RegGpio30PdW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_30_oe` reader - "]
pub type RegGpio30OeR = crate::BitReader;
#[doc = "Field `reg_gpio_30_oe` writer - "]
pub type RegGpio30OeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_30_func_sel` reader - "]
pub type RegGpio30FuncSelR = crate::FieldReader;
#[doc = "Field `reg_gpio_30_func_sel` writer - "]
pub type RegGpio30FuncSelW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Field `reg_gpio_30_int_mode_set` reader - "]
pub type RegGpio30IntModeSetR = crate::FieldReader;
#[doc = "Field `reg_gpio_30_int_mode_set` writer - "]
pub type RegGpio30IntModeSetW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `reg_gpio_30_int_clr` reader - "]
pub type RegGpio30IntClrR = crate::BitReader;
#[doc = "Field `reg_gpio_30_int_clr` writer - "]
pub type RegGpio30IntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `gpio_30_int_stat` reader - "]
pub type Gpio30IntStatR = crate::BitReader;
#[doc = "Field `reg_gpio_30_int_mask` reader - "]
pub type RegGpio30IntMaskR = crate::BitReader;
#[doc = "Field `reg_gpio_30_int_mask` writer - "]
pub type RegGpio30IntMaskW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_30_o` reader - "]
pub type RegGpio30OR = crate::BitReader;
#[doc = "Field `reg_gpio_30_o` writer - "]
pub type RegGpio30OW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_30_set` reader - "]
pub type RegGpio30SetR = crate::BitReader;
#[doc = "Field `reg_gpio_30_set` writer - "]
pub type RegGpio30SetW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_30_clr` reader - "]
pub type RegGpio30ClrR = crate::BitReader;
#[doc = "Field `reg_gpio_30_clr` writer - "]
pub type RegGpio30ClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_30_i` reader - "]
pub type RegGpio30IR = crate::BitReader;
#[doc = "Field `reg_gpio_30_mode` reader - "]
pub type RegGpio30ModeR = crate::FieldReader;
#[doc = "Field `reg_gpio_30_mode` writer - "]
pub type RegGpio30ModeW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_30_ie(&self) -> RegGpio30IeR {
        RegGpio30IeR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_30_smt(&self) -> RegGpio30SmtR {
        RegGpio30SmtR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_30_drv(&self) -> RegGpio30DrvR {
        RegGpio30DrvR::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_30_pu(&self) -> RegGpio30PuR {
        RegGpio30PuR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_30_pd(&self) -> RegGpio30PdR {
        RegGpio30PdR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn reg_gpio_30_oe(&self) -> RegGpio30OeR {
        RegGpio30OeR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn reg_gpio_30_func_sel(&self) -> RegGpio30FuncSelR {
        RegGpio30FuncSelR::new(((self.bits >> 8) & 0x1f) as u8)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn reg_gpio_30_int_mode_set(&self) -> RegGpio30IntModeSetR {
        RegGpio30IntModeSetR::new(((self.bits >> 16) & 0x0f) as u8)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn reg_gpio_30_int_clr(&self) -> RegGpio30IntClrR {
        RegGpio30IntClrR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn gpio_30_int_stat(&self) -> Gpio30IntStatR {
        Gpio30IntStatR::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn reg_gpio_30_int_mask(&self) -> RegGpio30IntMaskR {
        RegGpio30IntMaskR::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn reg_gpio_30_o(&self) -> RegGpio30OR {
        RegGpio30OR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn reg_gpio_30_set(&self) -> RegGpio30SetR {
        RegGpio30SetR::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn reg_gpio_30_clr(&self) -> RegGpio30ClrR {
        RegGpio30ClrR::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn reg_gpio_30_i(&self) -> RegGpio30IR {
        RegGpio30IR::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bits 30:31"]
    #[inline(always)]
    pub fn reg_gpio_30_mode(&self) -> RegGpio30ModeR {
        RegGpio30ModeR::new(((self.bits >> 30) & 3) as u8)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_30_ie(&mut self) -> RegGpio30IeW<'_, GpioCfg30Spec> {
        RegGpio30IeW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_30_smt(&mut self) -> RegGpio30SmtW<'_, GpioCfg30Spec> {
        RegGpio30SmtW::new(self, 1)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_30_drv(&mut self) -> RegGpio30DrvW<'_, GpioCfg30Spec> {
        RegGpio30DrvW::new(self, 2)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_30_pu(&mut self) -> RegGpio30PuW<'_, GpioCfg30Spec> {
        RegGpio30PuW::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_30_pd(&mut self) -> RegGpio30PdW<'_, GpioCfg30Spec> {
        RegGpio30PdW::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn reg_gpio_30_oe(&mut self) -> RegGpio30OeW<'_, GpioCfg30Spec> {
        RegGpio30OeW::new(self, 6)
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn reg_gpio_30_func_sel(&mut self) -> RegGpio30FuncSelW<'_, GpioCfg30Spec> {
        RegGpio30FuncSelW::new(self, 8)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn reg_gpio_30_int_mode_set(&mut self) -> RegGpio30IntModeSetW<'_, GpioCfg30Spec> {
        RegGpio30IntModeSetW::new(self, 16)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn reg_gpio_30_int_clr(&mut self) -> RegGpio30IntClrW<'_, GpioCfg30Spec> {
        RegGpio30IntClrW::new(self, 20)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn reg_gpio_30_int_mask(&mut self) -> RegGpio30IntMaskW<'_, GpioCfg30Spec> {
        RegGpio30IntMaskW::new(self, 22)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn reg_gpio_30_o(&mut self) -> RegGpio30OW<'_, GpioCfg30Spec> {
        RegGpio30OW::new(self, 24)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn reg_gpio_30_set(&mut self) -> RegGpio30SetW<'_, GpioCfg30Spec> {
        RegGpio30SetW::new(self, 25)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn reg_gpio_30_clr(&mut self) -> RegGpio30ClrW<'_, GpioCfg30Spec> {
        RegGpio30ClrW::new(self, 26)
    }
    #[doc = "Bits 30:31"]
    #[inline(always)]
    pub fn reg_gpio_30_mode(&mut self) -> RegGpio30ModeW<'_, GpioCfg30Spec> {
        RegGpio30ModeW::new(self, 30)
    }
}
#[doc = "gpio_cfg30 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg30::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg30::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpioCfg30Spec;
impl crate::RegisterSpec for GpioCfg30Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpio_cfg30::R`](R) reader structure"]
impl crate::Readable for GpioCfg30Spec {}
#[doc = "`write(|w| ..)` method takes [`gpio_cfg30::W`](W) writer structure"]
impl crate::Writable for GpioCfg30Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpio_cfg30 to value 0x0040_0b02"]
impl crate::Resettable for GpioCfg30Spec {
    const RESET_VALUE: u32 = 0x0040_0b02;
}
