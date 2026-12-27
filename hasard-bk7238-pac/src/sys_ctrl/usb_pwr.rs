#[doc = "Register `usb_pwr` reader"]
pub type R = crate::R<UsbPwrSpec>;
#[doc = "Register `usb_pwr` writer"]
pub type W = crate::W<UsbPwrSpec>;
#[doc = "Field `mem_pwd` reader - "]
pub type MemPwdR = crate::FieldReader<u16>;
#[doc = "Field `mem_pwd` writer - "]
pub type MemPwdW<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
#[doc = "Field `ble_pwd` reader - "]
pub type BlePwdR = crate::FieldReader<u16>;
#[doc = "Field `ble_pwd` writer - "]
pub type BlePwdW<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
impl R {
    #[doc = "Bits 0:15"]
    #[inline(always)]
    pub fn mem_pwd(&self) -> MemPwdR {
        MemPwdR::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31"]
    #[inline(always)]
    pub fn ble_pwd(&self) -> BlePwdR {
        BlePwdR::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15"]
    #[inline(always)]
    pub fn mem_pwd(&mut self) -> MemPwdW<'_, UsbPwrSpec> {
        MemPwdW::new(self, 0)
    }
    #[doc = "Bits 16:31"]
    #[inline(always)]
    pub fn ble_pwd(&mut self) -> BlePwdW<'_, UsbPwrSpec> {
        BlePwdW::new(self, 16)
    }
}
#[doc = "usb_pwr register\n\nYou can [`read`](crate::Reg::read) this register and get [`usb_pwr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`usb_pwr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct UsbPwrSpec;
impl crate::RegisterSpec for UsbPwrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`usb_pwr::R`](R) reader structure"]
impl crate::Readable for UsbPwrSpec {}
#[doc = "`write(|w| ..)` method takes [`usb_pwr::W`](W) writer structure"]
impl crate::Writable for UsbPwrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets usb_pwr to value 0"]
impl crate::Resettable for UsbPwrSpec {}
