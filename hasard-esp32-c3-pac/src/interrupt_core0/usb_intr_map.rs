#[doc = "Register `USB_INTR_MAP` reader"]
pub type R = crate::R<UsbIntrMapSpec>;
#[doc = "Register `USB_INTR_MAP` writer"]
pub type W = crate::W<UsbIntrMapSpec>;
#[doc = "Field `USB_INTR_MAP` reader - reg_core0_usb_intr_map"]
pub type UsbIntrMapR = crate::FieldReader;
#[doc = "Field `USB_INTR_MAP` writer - reg_core0_usb_intr_map"]
pub type UsbIntrMapW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
impl R {
    #[doc = "Bits 0:4 - reg_core0_usb_intr_map"]
    #[inline(always)]
    pub fn usb_intr_map(&self) -> UsbIntrMapR {
        UsbIntrMapR::new((self.bits & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:4 - reg_core0_usb_intr_map"]
    #[inline(always)]
    pub fn usb_intr_map(&mut self) -> UsbIntrMapW<'_, UsbIntrMapSpec> {
        UsbIntrMapW::new(self, 0)
    }
}
#[doc = "usb intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`usb_intr_map::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`usb_intr_map::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct UsbIntrMapSpec;
impl crate::RegisterSpec for UsbIntrMapSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`usb_intr_map::R`](R) reader structure"]
impl crate::Readable for UsbIntrMapSpec {}
#[doc = "`write(|w| ..)` method takes [`usb_intr_map::W`](W) writer structure"]
impl crate::Writable for UsbIntrMapSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets USB_INTR_MAP to value 0"]
impl crate::Resettable for UsbIntrMapSpec {}
