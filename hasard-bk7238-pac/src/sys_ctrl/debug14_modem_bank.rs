#[doc = "Register `debug14_modem_bank` reader"]
pub type R = crate::R<Debug14ModemBankSpec>;
#[doc = "Register `debug14_modem_bank` writer"]
pub type W = crate::W<Debug14ModemBankSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "debug14_modem_bank register\n\nYou can [`read`](crate::Reg::read) this register and get [`debug14_modem_bank::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`debug14_modem_bank::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Debug14ModemBankSpec;
impl crate::RegisterSpec for Debug14ModemBankSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`debug14_modem_bank::R`](R) reader structure"]
impl crate::Readable for Debug14ModemBankSpec {}
#[doc = "`write(|w| ..)` method takes [`debug14_modem_bank::W`](W) writer structure"]
impl crate::Writable for Debug14ModemBankSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets debug14_modem_bank to value 0"]
impl crate::Resettable for Debug14ModemBankSpec {}
