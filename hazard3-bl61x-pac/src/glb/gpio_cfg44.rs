#[doc = "Register `gpio_cfg44` reader"]
pub type R = crate::R<GpioCfg44Spec>;
#[doc = "Register `gpio_cfg44` writer"]
pub type W = crate::W<GpioCfg44Spec>;
#[doc = "Field `reg_gpio_44_ie` reader - "]
pub type RegGpio44IeR = crate::BitReader;
#[doc = "Field `reg_gpio_44_ie` writer - "]
pub type RegGpio44IeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_44_smt` reader - "]
pub type RegGpio44SmtR = crate::BitReader;
#[doc = "Field `reg_gpio_44_smt` writer - "]
pub type RegGpio44SmtW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_44_drv` reader - "]
pub type RegGpio44DrvR = crate::FieldReader;
#[doc = "Field `reg_gpio_44_drv` writer - "]
pub type RegGpio44DrvW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `reg_gpio_44_pu` reader - "]
pub type RegGpio44PuR = crate::BitReader;
#[doc = "Field `reg_gpio_44_pu` writer - "]
pub type RegGpio44PuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_gpio_44_pd` reader - "]
pub type RegGpio44PdR = crate::BitReader;
#[doc = "Field `reg_gpio_44_pd` writer - "]
pub type RegGpio44PdW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_44_ie(&self) -> RegGpio44IeR {
        RegGpio44IeR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_44_smt(&self) -> RegGpio44SmtR {
        RegGpio44SmtR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_44_drv(&self) -> RegGpio44DrvR {
        RegGpio44DrvR::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_44_pu(&self) -> RegGpio44PuR {
        RegGpio44PuR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_44_pd(&self) -> RegGpio44PdR {
        RegGpio44PdR::new(((self.bits >> 5) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg_gpio_44_ie(&mut self) -> RegGpio44IeW<'_, GpioCfg44Spec> {
        RegGpio44IeW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg_gpio_44_smt(&mut self) -> RegGpio44SmtW<'_, GpioCfg44Spec> {
        RegGpio44SmtW::new(self, 1)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn reg_gpio_44_drv(&mut self) -> RegGpio44DrvW<'_, GpioCfg44Spec> {
        RegGpio44DrvW::new(self, 2)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg_gpio_44_pu(&mut self) -> RegGpio44PuW<'_, GpioCfg44Spec> {
        RegGpio44PuW::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg_gpio_44_pd(&mut self) -> RegGpio44PdW<'_, GpioCfg44Spec> {
        RegGpio44PdW::new(self, 5)
    }
}
#[doc = "gpio_cfg44 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg44::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg44::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpioCfg44Spec;
impl crate::RegisterSpec for GpioCfg44Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpio_cfg44::R`](R) reader structure"]
impl crate::Readable for GpioCfg44Spec {}
#[doc = "`write(|w| ..)` method takes [`gpio_cfg44::W`](W) writer structure"]
impl crate::Writable for GpioCfg44Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpio_cfg44 to value 0x02"]
impl crate::Resettable for GpioCfg44Spec {
    const RESET_VALUE: u32 = 0x02;
}
