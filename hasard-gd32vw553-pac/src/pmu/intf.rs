#[doc = "Register `intf` reader"]
pub type R = crate::R<IntfSpec>;
#[doc = "Register `intf` writer"]
pub type W = crate::W<IntfSpec>;
#[doc = "Field `ble_ps_fallf` reader - < BLE power status falling edge interrupt flag"]
pub type BlePsFallfR = crate::BitReader;
#[doc = "Field `ble_ps_fallf` writer - < BLE power status falling edge interrupt flag"]
pub type BlePsFallfW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ble_ps_risef` reader - < BLE power status rising edge interrupt flag"]
pub type BlePsRisefR = crate::BitReader;
#[doc = "Field `ble_ps_risef` writer - < BLE power status rising edge interrupt flag"]
pub type BlePsRisefW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - < BLE power status falling edge interrupt flag"]
    #[inline(always)]
    pub fn ble_ps_fallf(&self) -> BlePsFallfR {
        BlePsFallfR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - < BLE power status rising edge interrupt flag"]
    #[inline(always)]
    pub fn ble_ps_risef(&self) -> BlePsRisefR {
        BlePsRisefR::new(((self.bits >> 1) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - < BLE power status falling edge interrupt flag"]
    #[inline(always)]
    pub fn ble_ps_fallf(&mut self) -> BlePsFallfW<'_, IntfSpec> {
        BlePsFallfW::new(self, 0)
    }
    #[doc = "Bit 1 - < BLE power status rising edge interrupt flag"]
    #[inline(always)]
    pub fn ble_ps_risef(&mut self) -> BlePsRisefW<'_, IntfSpec> {
        BlePsRisefW::new(self, 1)
    }
}
#[doc = "< PMU BLE interrupt flag register\n\nYou can [`read`](crate::Reg::read) this register and get [`intf::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`intf::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IntfSpec;
impl crate::RegisterSpec for IntfSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`intf::R`](R) reader structure"]
impl crate::Readable for IntfSpec {}
#[doc = "`write(|w| ..)` method takes [`intf::W`](W) writer structure"]
impl crate::Writable for IntfSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets intf to value 0"]
impl crate::Resettable for IntfSpec {}
