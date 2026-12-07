#[doc = "Register `gpio_cfg41` reader"]
pub type R = crate::R<GpioCfg41Spec>;
#[doc = "Register `gpio_cfg41` writer"]
pub type W = crate::W<GpioCfg41Spec>;
#[doc = "Field `reg_gpio_41_ie` reader - "]
pub type RegGpio41IeR = crate::BitReader;
#[doc = "Field `reg_gpio_41_ie` writer - "]
pub type RegGpio41IeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_41_smt` reader - "]
pub type RegGpio41SmtR = crate::BitReader;
#[doc = "Field `reg_gpio_41_smt` writer - "]
pub type RegGpio41SmtW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_41_drv` reader - "]
pub type RegGpio41DrvR = crate::FieldReader;
#[doc = "Field `reg_gpio_41_drv` writer - "]
pub type RegGpio41DrvW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `reg_gpio_41_pu` reader - "]
pub type RegGpio41PuR = crate::BitReader;
#[doc = "Field `reg_gpio_41_pu` writer - "]
pub type RegGpio41PuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_41_pd` reader - "]
pub type RegGpio41PdR = crate::BitReader;
#[doc = "Field `reg_gpio_41_pd` writer - "]
pub type RegGpio41PdW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_41_ie(&self) -> RegGpio41IeR {
        RegGpio41IeR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_41_smt(&self) -> RegGpio41SmtR {
        RegGpio41SmtR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_41_drv(&self) -> RegGpio41DrvR {
        RegGpio41DrvR::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_41_pu(&self) -> RegGpio41PuR {
        RegGpio41PuR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_41_pd(&self) -> RegGpio41PdR {
        RegGpio41PdR::new(((self.bits >> 5) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_41_ie(&mut self) -> RegGpio41IeW<'_, GpioCfg41Spec> {
        RegGpio41IeW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_41_smt(&mut self) -> RegGpio41SmtW<'_, GpioCfg41Spec> {
        RegGpio41SmtW::new(self, 1)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_41_drv(&mut self) -> RegGpio41DrvW<'_, GpioCfg41Spec> {
        RegGpio41DrvW::new(self, 2)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_41_pu(&mut self) -> RegGpio41PuW<'_, GpioCfg41Spec> {
        RegGpio41PuW::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_41_pd(&mut self) -> RegGpio41PdW<'_, GpioCfg41Spec> {
        RegGpio41PdW::new(self, 5)
    }
}
#[doc = "gpio_cfg41 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg41::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg41::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpioCfg41Spec;
impl crate::RegisterSpec for GpioCfg41Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpio_cfg41::R`](R) reader structure"]
impl crate::Readable for GpioCfg41Spec {}
#[doc = "`write(|w| ..)` method takes [`gpio_cfg41::W`](W) writer structure"]
impl crate::Writable for GpioCfg41Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpio_cfg41 to value 0x02"]
impl crate::Resettable for GpioCfg41Spec {
    const RESET_VALUE: u32 = 0x02;
}
