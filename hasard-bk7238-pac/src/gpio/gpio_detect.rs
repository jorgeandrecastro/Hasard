#[doc = "Register `gpio_detect` reader"]
pub type R = crate::R<GpioDetectSpec>;
#[doc = "Register `gpio_detect` writer"]
pub type W = crate::W<GpioDetectSpec>;
#[doc = "Field `is_over_temp_dect_bit` reader - "]
pub type IsOverTempDectBitR = crate::BitReader;
#[doc = "Field `is_over_temp_dect_bit` writer - "]
pub type IsOverTempDectBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `is_usb_plug_in_bit` reader - "]
pub type IsUsbPlugInBitR = crate::BitReader;
#[doc = "Field `is_usb_plug_in_bit` writer - "]
pub type IsUsbPlugInBitW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn is_over_temp_dect_bit(&self) -> IsOverTempDectBitR {
        IsOverTempDectBitR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn is_usb_plug_in_bit(&self) -> IsUsbPlugInBitR {
        IsUsbPlugInBitR::new(((self.bits >> 1) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn is_over_temp_dect_bit(&mut self) -> IsOverTempDectBitW<'_, GpioDetectSpec> {
        IsOverTempDectBitW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn is_usb_plug_in_bit(&mut self) -> IsUsbPlugInBitW<'_, GpioDetectSpec> {
        IsUsbPlugInBitW::new(self, 1)
    }
}
#[doc = "gpio_detect register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_detect::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_detect::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpioDetectSpec;
impl crate::RegisterSpec for GpioDetectSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpio_detect::R`](R) reader structure"]
impl crate::Readable for GpioDetectSpec {}
#[doc = "`write(|w| ..)` method takes [`gpio_detect::W`](W) writer structure"]
impl crate::Writable for GpioDetectSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpio_detect to value 0"]
impl crate::Resettable for GpioDetectSpec {}
