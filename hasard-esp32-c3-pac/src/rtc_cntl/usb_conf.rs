#[doc = "Register `USB_CONF` reader"]
pub type R = crate::R<UsbConfSpec>;
#[doc = "Register `USB_CONF` writer"]
pub type W = crate::W<UsbConfSpec>;
#[doc = "Field `IO_MUX_RESET_DISABLE` reader - disable io_mux reset"]
pub type IoMuxResetDisableR = crate::BitReader;
#[doc = "Field `IO_MUX_RESET_DISABLE` writer - disable io_mux reset"]
pub type IoMuxResetDisableW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 18 - disable io_mux reset"]
    #[inline(always)]
    pub fn io_mux_reset_disable(&self) -> IoMuxResetDisableR {
        IoMuxResetDisableR::new(((self.bits >> 18) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 18 - disable io_mux reset"]
    #[inline(always)]
    pub fn io_mux_reset_disable(&mut self) -> IoMuxResetDisableW<'_, UsbConfSpec> {
        IoMuxResetDisableW::new(self, 18)
    }
}
#[doc = "rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`usb_conf::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`usb_conf::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct UsbConfSpec;
impl crate::RegisterSpec for UsbConfSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`usb_conf::R`](R) reader structure"]
impl crate::Readable for UsbConfSpec {}
#[doc = "`write(|w| ..)` method takes [`usb_conf::W`](W) writer structure"]
impl crate::Writable for UsbConfSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets USB_CONF to value 0"]
impl crate::Resettable for UsbConfSpec {}
