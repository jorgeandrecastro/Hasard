#[doc = "Register `gpio_cfg1` reader"]
pub type R = crate::R<GpioCfg1Spec>;
#[doc = "Register `gpio_cfg1` writer"]
pub type W = crate::W<GpioCfg1Spec>;
#[doc = "Field `reg_gpio_1_ie` reader - "]
pub type RegGpio1IeR = crate::BitReader;
#[doc = "Field `reg_gpio_1_ie` writer - "]
pub type RegGpio1IeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_1_smt` reader - "]
pub type RegGpio1SmtR = crate::BitReader;
#[doc = "Field `reg_gpio_1_smt` writer - "]
pub type RegGpio1SmtW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_1_drv` reader - "]
pub type RegGpio1DrvR = crate::FieldReader;
#[doc = "Field `reg_gpio_1_drv` writer - "]
pub type RegGpio1DrvW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `reg_gpio_1_pu` reader - "]
pub type RegGpio1PuR = crate::BitReader;
#[doc = "Field `reg_gpio_1_pu` writer - "]
pub type RegGpio1PuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_1_pd` reader - "]
pub type RegGpio1PdR = crate::BitReader;
#[doc = "Field `reg_gpio_1_pd` writer - "]
pub type RegGpio1PdW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_1_oe` reader - "]
pub type RegGpio1OeR = crate::BitReader;
#[doc = "Field `reg_gpio_1_oe` writer - "]
pub type RegGpio1OeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_1_func_sel` reader - "]
pub type RegGpio1FuncSelR = crate::FieldReader;
#[doc = "Field `reg_gpio_1_func_sel` writer - "]
pub type RegGpio1FuncSelW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Field `reg_gpio_1_int_mode_set` reader - "]
pub type RegGpio1IntModeSetR = crate::FieldReader;
#[doc = "Field `reg_gpio_1_int_mode_set` writer - "]
pub type RegGpio1IntModeSetW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `reg_gpio_1_int_clr` reader - "]
pub type RegGpio1IntClrR = crate::BitReader;
#[doc = "Field `reg_gpio_1_int_clr` writer - "]
pub type RegGpio1IntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `gpio_1_int_stat` reader - "]
pub type Gpio1IntStatR = crate::BitReader;
#[doc = "Field `reg_gpio_1_int_mask` reader - "]
pub type RegGpio1IntMaskR = crate::BitReader;
#[doc = "Field `reg_gpio_1_int_mask` writer - "]
pub type RegGpio1IntMaskW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_1_o` reader - "]
pub type RegGpio1OR = crate::BitReader;
#[doc = "Field `reg_gpio_1_o` writer - "]
pub type RegGpio1OW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_1_set` reader - "]
pub type RegGpio1SetR = crate::BitReader;
#[doc = "Field `reg_gpio_1_set` writer - "]
pub type RegGpio1SetW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_1_clr` reader - "]
pub type RegGpio1ClrR = crate::BitReader;
#[doc = "Field `reg_gpio_1_clr` writer - "]
pub type RegGpio1ClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_1_i` reader - "]
pub type RegGpio1IR = crate::BitReader;
#[doc = "Field `reg_gpio_1_mode` reader - "]
pub type RegGpio1ModeR = crate::FieldReader;
#[doc = "Field `reg_gpio_1_mode` writer - "]
pub type RegGpio1ModeW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_1_ie(&self) -> RegGpio1IeR {
        RegGpio1IeR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_1_smt(&self) -> RegGpio1SmtR {
        RegGpio1SmtR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_1_drv(&self) -> RegGpio1DrvR {
        RegGpio1DrvR::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_1_pu(&self) -> RegGpio1PuR {
        RegGpio1PuR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_1_pd(&self) -> RegGpio1PdR {
        RegGpio1PdR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn reg_gpio_1_oe(&self) -> RegGpio1OeR {
        RegGpio1OeR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn reg_gpio_1_func_sel(&self) -> RegGpio1FuncSelR {
        RegGpio1FuncSelR::new(((self.bits >> 8) & 0x1f) as u8)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn reg_gpio_1_int_mode_set(&self) -> RegGpio1IntModeSetR {
        RegGpio1IntModeSetR::new(((self.bits >> 16) & 0x0f) as u8)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn reg_gpio_1_int_clr(&self) -> RegGpio1IntClrR {
        RegGpio1IntClrR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn gpio_1_int_stat(&self) -> Gpio1IntStatR {
        Gpio1IntStatR::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn reg_gpio_1_int_mask(&self) -> RegGpio1IntMaskR {
        RegGpio1IntMaskR::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn reg_gpio_1_o(&self) -> RegGpio1OR {
        RegGpio1OR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn reg_gpio_1_set(&self) -> RegGpio1SetR {
        RegGpio1SetR::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn reg_gpio_1_clr(&self) -> RegGpio1ClrR {
        RegGpio1ClrR::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn reg_gpio_1_i(&self) -> RegGpio1IR {
        RegGpio1IR::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bits 30:31"]
    #[inline(always)]
    pub fn reg_gpio_1_mode(&self) -> RegGpio1ModeR {
        RegGpio1ModeR::new(((self.bits >> 30) & 3) as u8)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_1_ie(&mut self) -> RegGpio1IeW<'_, GpioCfg1Spec> {
        RegGpio1IeW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_1_smt(&mut self) -> RegGpio1SmtW<'_, GpioCfg1Spec> {
        RegGpio1SmtW::new(self, 1)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_1_drv(&mut self) -> RegGpio1DrvW<'_, GpioCfg1Spec> {
        RegGpio1DrvW::new(self, 2)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_1_pu(&mut self) -> RegGpio1PuW<'_, GpioCfg1Spec> {
        RegGpio1PuW::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_1_pd(&mut self) -> RegGpio1PdW<'_, GpioCfg1Spec> {
        RegGpio1PdW::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn reg_gpio_1_oe(&mut self) -> RegGpio1OeW<'_, GpioCfg1Spec> {
        RegGpio1OeW::new(self, 6)
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn reg_gpio_1_func_sel(&mut self) -> RegGpio1FuncSelW<'_, GpioCfg1Spec> {
        RegGpio1FuncSelW::new(self, 8)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn reg_gpio_1_int_mode_set(&mut self) -> RegGpio1IntModeSetW<'_, GpioCfg1Spec> {
        RegGpio1IntModeSetW::new(self, 16)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn reg_gpio_1_int_clr(&mut self) -> RegGpio1IntClrW<'_, GpioCfg1Spec> {
        RegGpio1IntClrW::new(self, 20)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn reg_gpio_1_int_mask(&mut self) -> RegGpio1IntMaskW<'_, GpioCfg1Spec> {
        RegGpio1IntMaskW::new(self, 22)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn reg_gpio_1_o(&mut self) -> RegGpio1OW<'_, GpioCfg1Spec> {
        RegGpio1OW::new(self, 24)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn reg_gpio_1_set(&mut self) -> RegGpio1SetW<'_, GpioCfg1Spec> {
        RegGpio1SetW::new(self, 25)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn reg_gpio_1_clr(&mut self) -> RegGpio1ClrW<'_, GpioCfg1Spec> {
        RegGpio1ClrW::new(self, 26)
    }
    #[doc = "Bits 30:31"]
    #[inline(always)]
    pub fn reg_gpio_1_mode(&mut self) -> RegGpio1ModeW<'_, GpioCfg1Spec> {
        RegGpio1ModeW::new(self, 30)
    }
}
#[doc = "gpio_cfg1 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpioCfg1Spec;
impl crate::RegisterSpec for GpioCfg1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpio_cfg1::R`](R) reader structure"]
impl crate::Readable for GpioCfg1Spec {}
#[doc = "`write(|w| ..)` method takes [`gpio_cfg1::W`](W) writer structure"]
impl crate::Writable for GpioCfg1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpio_cfg1 to value 0x0040_0b02"]
impl crate::Resettable for GpioCfg1Spec {
    const RESET_VALUE: u32 = 0x0040_0b02;
}
