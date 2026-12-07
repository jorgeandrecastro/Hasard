#[doc = "Register `gpio_cfg38` reader"]
pub type R = crate::R<GpioCfg38Spec>;
#[doc = "Register `gpio_cfg38` writer"]
pub type W = crate::W<GpioCfg38Spec>;
#[doc = "Field `reg_gpio_38_ie` reader - "]
pub type RegGpio38IeR = crate::BitReader;
#[doc = "Field `reg_gpio_38_ie` writer - "]
pub type RegGpio38IeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_38_smt` reader - "]
pub type RegGpio38SmtR = crate::BitReader;
#[doc = "Field `reg_gpio_38_smt` writer - "]
pub type RegGpio38SmtW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_38_drv` reader - "]
pub type RegGpio38DrvR = crate::FieldReader;
#[doc = "Field `reg_gpio_38_drv` writer - "]
pub type RegGpio38DrvW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `reg_gpio_38_pu` reader - "]
pub type RegGpio38PuR = crate::BitReader;
#[doc = "Field `reg_gpio_38_pu` writer - "]
pub type RegGpio38PuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_38_pd` reader - "]
pub type RegGpio38PdR = crate::BitReader;
#[doc = "Field `reg_gpio_38_pd` writer - "]
pub type RegGpio38PdW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_38_ie(&self) -> RegGpio38IeR {
        RegGpio38IeR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_38_smt(&self) -> RegGpio38SmtR {
        RegGpio38SmtR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_38_drv(&self) -> RegGpio38DrvR {
        RegGpio38DrvR::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_38_pu(&self) -> RegGpio38PuR {
        RegGpio38PuR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_38_pd(&self) -> RegGpio38PdR {
        RegGpio38PdR::new(((self.bits >> 5) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_38_ie(&mut self) -> RegGpio38IeW<'_, GpioCfg38Spec> {
        RegGpio38IeW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_38_smt(&mut self) -> RegGpio38SmtW<'_, GpioCfg38Spec> {
        RegGpio38SmtW::new(self, 1)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_38_drv(&mut self) -> RegGpio38DrvW<'_, GpioCfg38Spec> {
        RegGpio38DrvW::new(self, 2)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_38_pu(&mut self) -> RegGpio38PuW<'_, GpioCfg38Spec> {
        RegGpio38PuW::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_38_pd(&mut self) -> RegGpio38PdW<'_, GpioCfg38Spec> {
        RegGpio38PdW::new(self, 5)
    }
}
#[doc = "gpio_cfg38 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg38::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg38::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpioCfg38Spec;
impl crate::RegisterSpec for GpioCfg38Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpio_cfg38::R`](R) reader structure"]
impl crate::Readable for GpioCfg38Spec {}
#[doc = "`write(|w| ..)` method takes [`gpio_cfg38::W`](W) writer structure"]
impl crate::Writable for GpioCfg38Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpio_cfg38 to value 0x02"]
impl crate::Resettable for GpioCfg38Spec {
    const RESET_VALUE: u32 = 0x02;
}
