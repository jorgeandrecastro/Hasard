#[doc = "Register `pwr_mac_modem` reader"]
pub type R = crate::R<PwrMacModemSpec>;
#[doc = "Register `pwr_mac_modem` writer"]
pub type W = crate::W<PwrMacModemSpec>;
#[doc = "Field `modem_pwd` reader - "]
pub type ModemPwdR = crate::FieldReader<u16>;
#[doc = "Field `modem_pwd` writer - "]
pub type ModemPwdW<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
#[doc = "Field `mac_pwd` reader - "]
pub type MacPwdR = crate::FieldReader<u16>;
#[doc = "Field `mac_pwd` writer - "]
pub type MacPwdW<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
impl R {
    #[doc = "Bits 0:15"]
    #[inline(always)]
    pub fn modem_pwd(&self) -> ModemPwdR {
        ModemPwdR::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31"]
    #[inline(always)]
    pub fn mac_pwd(&self) -> MacPwdR {
        MacPwdR::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15"]
    #[inline(always)]
    pub fn modem_pwd(&mut self) -> ModemPwdW<'_, PwrMacModemSpec> {
        ModemPwdW::new(self, 0)
    }
    #[doc = "Bits 16:31"]
    #[inline(always)]
    pub fn mac_pwd(&mut self) -> MacPwdW<'_, PwrMacModemSpec> {
        MacPwdW::new(self, 16)
    }
}
#[doc = "pwr_mac_modem register\n\nYou can [`read`](crate::Reg::read) this register and get [`pwr_mac_modem::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwr_mac_modem::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PwrMacModemSpec;
impl crate::RegisterSpec for PwrMacModemSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pwr_mac_modem::R`](R) reader structure"]
impl crate::Readable for PwrMacModemSpec {}
#[doc = "`write(|w| ..)` method takes [`pwr_mac_modem::W`](W) writer structure"]
impl crate::Writable for PwrMacModemSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets pwr_mac_modem to value 0"]
impl crate::Resettable for PwrMacModemSpec {}
