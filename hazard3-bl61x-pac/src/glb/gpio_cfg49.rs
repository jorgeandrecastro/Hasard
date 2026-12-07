#[doc = "Register `gpio_cfg49` reader"]
pub type R = crate::R<GpioCfg49Spec>;
#[doc = "Register `gpio_cfg49` writer"]
pub type W = crate::W<GpioCfg49Spec>;
#[doc = "Field `reg_gpio_49_ie` reader - "]
pub type RegGpio49IeR = crate::BitReader;
#[doc = "Field `reg_gpio_49_ie` writer - "]
pub type RegGpio49IeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_49_smt` reader - "]
pub type RegGpio49SmtR = crate::BitReader;
#[doc = "Field `reg_gpio_49_smt` writer - "]
pub type RegGpio49SmtW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_49_drv` reader - "]
pub type RegGpio49DrvR = crate::FieldReader;
#[doc = "Field `reg_gpio_49_drv` writer - "]
pub type RegGpio49DrvW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `reg_gpio_49_pu` reader - "]
pub type RegGpio49PuR = crate::BitReader;
#[doc = "Field `reg_gpio_49_pu` writer - "]
pub type RegGpio49PuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_49_pd` reader - "]
pub type RegGpio49PdR = crate::BitReader;
#[doc = "Field `reg_gpio_49_pd` writer - "]
pub type RegGpio49PdW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_49_ie(&self) -> RegGpio49IeR {
        RegGpio49IeR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_49_smt(&self) -> RegGpio49SmtR {
        RegGpio49SmtR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_49_drv(&self) -> RegGpio49DrvR {
        RegGpio49DrvR::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_49_pu(&self) -> RegGpio49PuR {
        RegGpio49PuR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_49_pd(&self) -> RegGpio49PdR {
        RegGpio49PdR::new(((self.bits >> 5) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_49_ie(&mut self) -> RegGpio49IeW<'_, GpioCfg49Spec> {
        RegGpio49IeW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_49_smt(&mut self) -> RegGpio49SmtW<'_, GpioCfg49Spec> {
        RegGpio49SmtW::new(self, 1)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_49_drv(&mut self) -> RegGpio49DrvW<'_, GpioCfg49Spec> {
        RegGpio49DrvW::new(self, 2)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_49_pu(&mut self) -> RegGpio49PuW<'_, GpioCfg49Spec> {
        RegGpio49PuW::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_49_pd(&mut self) -> RegGpio49PdW<'_, GpioCfg49Spec> {
        RegGpio49PdW::new(self, 5)
    }
}
#[doc = "gpio_cfg49 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg49::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg49::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpioCfg49Spec;
impl crate::RegisterSpec for GpioCfg49Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpio_cfg49::R`](R) reader structure"]
impl crate::Readable for GpioCfg49Spec {}
#[doc = "`write(|w| ..)` method takes [`gpio_cfg49::W`](W) writer structure"]
impl crate::Writable for GpioCfg49Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpio_cfg49 to value 0x02"]
impl crate::Resettable for GpioCfg49Spec {
    const RESET_VALUE: u32 = 0x02;
}
