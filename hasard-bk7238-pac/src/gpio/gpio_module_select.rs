#[doc = "Register `gpio_module_select` reader"]
pub type R = crate::R<GpioModuleSelectSpec>;
#[doc = "Register `gpio_module_select` writer"]
pub type W = crate::W<GpioModuleSelectSpec>;
#[doc = "Field `gpio_spi_module` reader - "]
pub type GpioSpiModuleR = crate::FieldReader;
#[doc = "Field `gpio_spi_module` writer - "]
pub type GpioSpiModuleW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `gpio_sd_module` reader - "]
pub type GpioSdModuleR = crate::FieldReader;
#[doc = "Field `gpio_sd_module` writer - "]
pub type GpioSdModuleW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bits 0:1"]
    #[inline(always)]
    pub fn gpio_spi_module(&self) -> GpioSpiModuleR {
        GpioSpiModuleR::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn gpio_sd_module(&self) -> GpioSdModuleR {
        GpioSdModuleR::new(((self.bits >> 2) & 3) as u8)
    }
}
impl W {
    #[doc = "Bits 0:1"]
    #[inline(always)]
    pub fn gpio_spi_module(&mut self) -> GpioSpiModuleW<'_, GpioModuleSelectSpec> {
        GpioSpiModuleW::new(self, 0)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn gpio_sd_module(&mut self) -> GpioSdModuleW<'_, GpioModuleSelectSpec> {
        GpioSdModuleW::new(self, 2)
    }
}
#[doc = "gpio_module_select register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_module_select::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_module_select::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpioModuleSelectSpec;
impl crate::RegisterSpec for GpioModuleSelectSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpio_module_select::R`](R) reader structure"]
impl crate::Readable for GpioModuleSelectSpec {}
#[doc = "`write(|w| ..)` method takes [`gpio_module_select::W`](W) writer structure"]
impl crate::Writable for GpioModuleSelectSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpio_module_select to value 0"]
impl crate::Resettable for GpioModuleSelectSpec {}
