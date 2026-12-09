#[doc = "Register `gpio_cfg23` reader"]
pub type R = crate::R<GpioCfg23Spec>;
#[doc = "Register `gpio_cfg23` writer"]
pub type W = crate::W<GpioCfg23Spec>;
#[doc = "Field `reg_gpio_23_ie` reader - "]
pub type RegGpio23IeR = crate::BitReader;
#[doc = "Field `reg_gpio_23_ie` writer - "]
pub type RegGpio23IeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_23_smt` reader - "]
pub type RegGpio23SmtR = crate::BitReader;
#[doc = "Field `reg_gpio_23_smt` writer - "]
pub type RegGpio23SmtW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_23_drv` reader - "]
pub type RegGpio23DrvR = crate::FieldReader;
#[doc = "Field `reg_gpio_23_drv` writer - "]
pub type RegGpio23DrvW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `reg_gpio_23_pu` reader - "]
pub type RegGpio23PuR = crate::BitReader;
#[doc = "Field `reg_gpio_23_pu` writer - "]
pub type RegGpio23PuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_23_pd` reader - "]
pub type RegGpio23PdR = crate::BitReader;
#[doc = "Field `reg_gpio_23_pd` writer - "]
pub type RegGpio23PdW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_23_oe` reader - "]
pub type RegGpio23OeR = crate::BitReader;
#[doc = "Field `reg_gpio_23_oe` writer - "]
pub type RegGpio23OeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_23_func_sel` reader - "]
pub type RegGpio23FuncSelR = crate::FieldReader;
#[doc = "Field `reg_gpio_23_func_sel` writer - "]
pub type RegGpio23FuncSelW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Field `reg_gpio_23_int_mode_set` reader - "]
pub type RegGpio23IntModeSetR = crate::FieldReader;
#[doc = "Field `reg_gpio_23_int_mode_set` writer - "]
pub type RegGpio23IntModeSetW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `reg_gpio_23_int_clr` reader - "]
pub type RegGpio23IntClrR = crate::BitReader;
#[doc = "Field `reg_gpio_23_int_clr` writer - "]
pub type RegGpio23IntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `gpio_23_int_stat` reader - "]
pub type Gpio23IntStatR = crate::BitReader;
#[doc = "Field `reg_gpio_23_int_mask` reader - "]
pub type RegGpio23IntMaskR = crate::BitReader;
#[doc = "Field `reg_gpio_23_int_mask` writer - "]
pub type RegGpio23IntMaskW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_23_o` reader - "]
pub type RegGpio23OR = crate::BitReader;
#[doc = "Field `reg_gpio_23_o` writer - "]
pub type RegGpio23OW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_23_set` reader - "]
pub type RegGpio23SetR = crate::BitReader;
#[doc = "Field `reg_gpio_23_set` writer - "]
pub type RegGpio23SetW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_23_clr` reader - "]
pub type RegGpio23ClrR = crate::BitReader;
#[doc = "Field `reg_gpio_23_clr` writer - "]
pub type RegGpio23ClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_23_i` reader - "]
pub type RegGpio23IR = crate::BitReader;
#[doc = "Field `reg_gpio_23_mode` reader - "]
pub type RegGpio23ModeR = crate::FieldReader;
#[doc = "Field `reg_gpio_23_mode` writer - "]
pub type RegGpio23ModeW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_23_ie(&self) -> RegGpio23IeR {
        RegGpio23IeR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_23_smt(&self) -> RegGpio23SmtR {
        RegGpio23SmtR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_23_drv(&self) -> RegGpio23DrvR {
        RegGpio23DrvR::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_23_pu(&self) -> RegGpio23PuR {
        RegGpio23PuR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_23_pd(&self) -> RegGpio23PdR {
        RegGpio23PdR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn reg_gpio_23_oe(&self) -> RegGpio23OeR {
        RegGpio23OeR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn reg_gpio_23_func_sel(&self) -> RegGpio23FuncSelR {
        RegGpio23FuncSelR::new(((self.bits >> 8) & 0x1f) as u8)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn reg_gpio_23_int_mode_set(&self) -> RegGpio23IntModeSetR {
        RegGpio23IntModeSetR::new(((self.bits >> 16) & 0x0f) as u8)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn reg_gpio_23_int_clr(&self) -> RegGpio23IntClrR {
        RegGpio23IntClrR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn gpio_23_int_stat(&self) -> Gpio23IntStatR {
        Gpio23IntStatR::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn reg_gpio_23_int_mask(&self) -> RegGpio23IntMaskR {
        RegGpio23IntMaskR::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn reg_gpio_23_o(&self) -> RegGpio23OR {
        RegGpio23OR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn reg_gpio_23_set(&self) -> RegGpio23SetR {
        RegGpio23SetR::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn reg_gpio_23_clr(&self) -> RegGpio23ClrR {
        RegGpio23ClrR::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn reg_gpio_23_i(&self) -> RegGpio23IR {
        RegGpio23IR::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bits 30:31"]
    #[inline(always)]
    pub fn reg_gpio_23_mode(&self) -> RegGpio23ModeR {
        RegGpio23ModeR::new(((self.bits >> 30) & 3) as u8)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_23_ie(&mut self) -> RegGpio23IeW<'_, GpioCfg23Spec> {
        RegGpio23IeW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_23_smt(&mut self) -> RegGpio23SmtW<'_, GpioCfg23Spec> {
        RegGpio23SmtW::new(self, 1)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_23_drv(&mut self) -> RegGpio23DrvW<'_, GpioCfg23Spec> {
        RegGpio23DrvW::new(self, 2)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_23_pu(&mut self) -> RegGpio23PuW<'_, GpioCfg23Spec> {
        RegGpio23PuW::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_23_pd(&mut self) -> RegGpio23PdW<'_, GpioCfg23Spec> {
        RegGpio23PdW::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn reg_gpio_23_oe(&mut self) -> RegGpio23OeW<'_, GpioCfg23Spec> {
        RegGpio23OeW::new(self, 6)
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn reg_gpio_23_func_sel(&mut self) -> RegGpio23FuncSelW<'_, GpioCfg23Spec> {
        RegGpio23FuncSelW::new(self, 8)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn reg_gpio_23_int_mode_set(&mut self) -> RegGpio23IntModeSetW<'_, GpioCfg23Spec> {
        RegGpio23IntModeSetW::new(self, 16)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn reg_gpio_23_int_clr(&mut self) -> RegGpio23IntClrW<'_, GpioCfg23Spec> {
        RegGpio23IntClrW::new(self, 20)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn reg_gpio_23_int_mask(&mut self) -> RegGpio23IntMaskW<'_, GpioCfg23Spec> {
        RegGpio23IntMaskW::new(self, 22)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn reg_gpio_23_o(&mut self) -> RegGpio23OW<'_, GpioCfg23Spec> {
        RegGpio23OW::new(self, 24)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn reg_gpio_23_set(&mut self) -> RegGpio23SetW<'_, GpioCfg23Spec> {
        RegGpio23SetW::new(self, 25)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn reg_gpio_23_clr(&mut self) -> RegGpio23ClrW<'_, GpioCfg23Spec> {
        RegGpio23ClrW::new(self, 26)
    }
    #[doc = "Bits 30:31"]
    #[inline(always)]
    pub fn reg_gpio_23_mode(&mut self) -> RegGpio23ModeW<'_, GpioCfg23Spec> {
        RegGpio23ModeW::new(self, 30)
    }
}
#[doc = "gpio_cfg23 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg23::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg23::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpioCfg23Spec;
impl crate::RegisterSpec for GpioCfg23Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpio_cfg23::R`](R) reader structure"]
impl crate::Readable for GpioCfg23Spec {}
#[doc = "`write(|w| ..)` method takes [`gpio_cfg23::W`](W) writer structure"]
impl crate::Writable for GpioCfg23Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpio_cfg23 to value 0x0040_0b02"]
impl crate::Resettable for GpioCfg23Spec {
    const RESET_VALUE: u32 = 0x0040_0b02;
}
