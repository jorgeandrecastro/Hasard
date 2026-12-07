#[doc = "Register `gpio_cfg12` reader"]
pub type R = crate::R<GpioCfg12Spec>;
#[doc = "Register `gpio_cfg12` writer"]
pub type W = crate::W<GpioCfg12Spec>;
#[doc = "Field `reg_gpio_12_ie` reader - "]
pub type RegGpio12IeR = crate::BitReader;
#[doc = "Field `reg_gpio_12_ie` writer - "]
pub type RegGpio12IeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_12_smt` reader - "]
pub type RegGpio12SmtR = crate::BitReader;
#[doc = "Field `reg_gpio_12_smt` writer - "]
pub type RegGpio12SmtW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_12_drv` reader - "]
pub type RegGpio12DrvR = crate::FieldReader;
#[doc = "Field `reg_gpio_12_drv` writer - "]
pub type RegGpio12DrvW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `reg_gpio_12_pu` reader - "]
pub type RegGpio12PuR = crate::BitReader;
#[doc = "Field `reg_gpio_12_pu` writer - "]
pub type RegGpio12PuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_12_pd` reader - "]
pub type RegGpio12PdR = crate::BitReader;
#[doc = "Field `reg_gpio_12_pd` writer - "]
pub type RegGpio12PdW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_12_oe` reader - "]
pub type RegGpio12OeR = crate::BitReader;
#[doc = "Field `reg_gpio_12_oe` writer - "]
pub type RegGpio12OeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_12_func_sel` reader - "]
pub type RegGpio12FuncSelR = crate::FieldReader;
#[doc = "Field `reg_gpio_12_func_sel` writer - "]
pub type RegGpio12FuncSelW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Field `reg_gpio_12_int_mode_set` reader - "]
pub type RegGpio12IntModeSetR = crate::FieldReader;
#[doc = "Field `reg_gpio_12_int_mode_set` writer - "]
pub type RegGpio12IntModeSetW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `reg_gpio_12_int_clr` reader - "]
pub type RegGpio12IntClrR = crate::BitReader;
#[doc = "Field `reg_gpio_12_int_clr` writer - "]
pub type RegGpio12IntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `gpio_12_int_stat` reader - "]
pub type Gpio12IntStatR = crate::BitReader;
#[doc = "Field `reg_gpio_12_int_mask` reader - "]
pub type RegGpio12IntMaskR = crate::BitReader;
#[doc = "Field `reg_gpio_12_int_mask` writer - "]
pub type RegGpio12IntMaskW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_12_o` reader - "]
pub type RegGpio12OR = crate::BitReader;
#[doc = "Field `reg_gpio_12_o` writer - "]
pub type RegGpio12OW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_12_set` reader - "]
pub type RegGpio12SetR = crate::BitReader;
#[doc = "Field `reg_gpio_12_set` writer - "]
pub type RegGpio12SetW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_12_clr` reader - "]
pub type RegGpio12ClrR = crate::BitReader;
#[doc = "Field `reg_gpio_12_clr` writer - "]
pub type RegGpio12ClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_12_i` reader - "]
pub type RegGpio12IR = crate::BitReader;
#[doc = "Field `reg_gpio_12_mode` reader - "]
pub type RegGpio12ModeR = crate::FieldReader;
#[doc = "Field `reg_gpio_12_mode` writer - "]
pub type RegGpio12ModeW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_12_ie(&self) -> RegGpio12IeR {
        RegGpio12IeR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_12_smt(&self) -> RegGpio12SmtR {
        RegGpio12SmtR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_12_drv(&self) -> RegGpio12DrvR {
        RegGpio12DrvR::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_12_pu(&self) -> RegGpio12PuR {
        RegGpio12PuR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_12_pd(&self) -> RegGpio12PdR {
        RegGpio12PdR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn reg_gpio_12_oe(&self) -> RegGpio12OeR {
        RegGpio12OeR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn reg_gpio_12_func_sel(&self) -> RegGpio12FuncSelR {
        RegGpio12FuncSelR::new(((self.bits >> 8) & 0x1f) as u8)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn reg_gpio_12_int_mode_set(&self) -> RegGpio12IntModeSetR {
        RegGpio12IntModeSetR::new(((self.bits >> 16) & 0x0f) as u8)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn reg_gpio_12_int_clr(&self) -> RegGpio12IntClrR {
        RegGpio12IntClrR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn gpio_12_int_stat(&self) -> Gpio12IntStatR {
        Gpio12IntStatR::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn reg_gpio_12_int_mask(&self) -> RegGpio12IntMaskR {
        RegGpio12IntMaskR::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn reg_gpio_12_o(&self) -> RegGpio12OR {
        RegGpio12OR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn reg_gpio_12_set(&self) -> RegGpio12SetR {
        RegGpio12SetR::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn reg_gpio_12_clr(&self) -> RegGpio12ClrR {
        RegGpio12ClrR::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn reg_gpio_12_i(&self) -> RegGpio12IR {
        RegGpio12IR::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bits 30:31"]
    #[inline(always)]
    pub fn reg_gpio_12_mode(&self) -> RegGpio12ModeR {
        RegGpio12ModeR::new(((self.bits >> 30) & 3) as u8)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_12_ie(&mut self) -> RegGpio12IeW<'_, GpioCfg12Spec> {
        RegGpio12IeW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_12_smt(&mut self) -> RegGpio12SmtW<'_, GpioCfg12Spec> {
        RegGpio12SmtW::new(self, 1)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_12_drv(&mut self) -> RegGpio12DrvW<'_, GpioCfg12Spec> {
        RegGpio12DrvW::new(self, 2)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_12_pu(&mut self) -> RegGpio12PuW<'_, GpioCfg12Spec> {
        RegGpio12PuW::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_12_pd(&mut self) -> RegGpio12PdW<'_, GpioCfg12Spec> {
        RegGpio12PdW::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn reg_gpio_12_oe(&mut self) -> RegGpio12OeW<'_, GpioCfg12Spec> {
        RegGpio12OeW::new(self, 6)
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn reg_gpio_12_func_sel(&mut self) -> RegGpio12FuncSelW<'_, GpioCfg12Spec> {
        RegGpio12FuncSelW::new(self, 8)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn reg_gpio_12_int_mode_set(&mut self) -> RegGpio12IntModeSetW<'_, GpioCfg12Spec> {
        RegGpio12IntModeSetW::new(self, 16)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn reg_gpio_12_int_clr(&mut self) -> RegGpio12IntClrW<'_, GpioCfg12Spec> {
        RegGpio12IntClrW::new(self, 20)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn reg_gpio_12_int_mask(&mut self) -> RegGpio12IntMaskW<'_, GpioCfg12Spec> {
        RegGpio12IntMaskW::new(self, 22)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn reg_gpio_12_o(&mut self) -> RegGpio12OW<'_, GpioCfg12Spec> {
        RegGpio12OW::new(self, 24)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn reg_gpio_12_set(&mut self) -> RegGpio12SetW<'_, GpioCfg12Spec> {
        RegGpio12SetW::new(self, 25)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn reg_gpio_12_clr(&mut self) -> RegGpio12ClrW<'_, GpioCfg12Spec> {
        RegGpio12ClrW::new(self, 26)
    }
    #[doc = "Bits 30:31"]
    #[inline(always)]
    pub fn reg_gpio_12_mode(&mut self) -> RegGpio12ModeW<'_, GpioCfg12Spec> {
        RegGpio12ModeW::new(self, 30)
    }
}
#[doc = "gpio_cfg12 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg12::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg12::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpioCfg12Spec;
impl crate::RegisterSpec for GpioCfg12Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpio_cfg12::R`](R) reader structure"]
impl crate::Readable for GpioCfg12Spec {}
#[doc = "`write(|w| ..)` method takes [`gpio_cfg12::W`](W) writer structure"]
impl crate::Writable for GpioCfg12Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpio_cfg12 to value 0x0040_0f03"]
impl crate::Resettable for GpioCfg12Spec {
    const RESET_VALUE: u32 = 0x0040_0f03;
}
