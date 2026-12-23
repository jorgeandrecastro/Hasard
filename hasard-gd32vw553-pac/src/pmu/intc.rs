#[doc = "Register `intc` reader"]
pub type R = crate::R<IntcSpec>;
#[doc = "Register `intc` writer"]
pub type W = crate::W<IntcSpec>;
#[doc = "Field `ble_ps_fallfc` reader - < clear BLE power status falling edge interrupt flag"]
pub type BlePsFallfcR = crate::BitReader;
#[doc = "Field `ble_ps_fallfc` writer - < clear BLE power status falling edge interrupt flag"]
pub type BlePsFallfcW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ble_ps_risefc` reader - < clear BLE power status rising edge interrupt flag"]
pub type BlePsRisefcR = crate::BitReader;
#[doc = "Field `ble_ps_risefc` writer - < clear BLE power status rising edge interrupt flag"]
pub type BlePsRisefcW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - < clear BLE power status falling edge interrupt flag"]
    #[inline(always)]
    pub fn ble_ps_fallfc(&self) -> BlePsFallfcR {
        BlePsFallfcR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - < clear BLE power status rising edge interrupt flag"]
    #[inline(always)]
    pub fn ble_ps_risefc(&self) -> BlePsRisefcR {
        BlePsRisefcR::new(((self.bits >> 1) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - < clear BLE power status falling edge interrupt flag"]
    #[inline(always)]
    pub fn ble_ps_fallfc(&mut self) -> BlePsFallfcW<'_, IntcSpec> {
        BlePsFallfcW::new(self, 0)
    }
    #[doc = "Bit 1 - < clear BLE power status rising edge interrupt flag"]
    #[inline(always)]
    pub fn ble_ps_risefc(&mut self) -> BlePsRisefcW<'_, IntcSpec> {
        BlePsRisefcW::new(self, 1)
    }
}
#[doc = "< PMU BLE interrupt clear register\n\nYou can [`read`](crate::Reg::read) this register and get [`intc::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`intc::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IntcSpec;
impl crate::RegisterSpec for IntcSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`intc::R`](R) reader structure"]
impl crate::Readable for IntcSpec {}
#[doc = "`write(|w| ..)` method takes [`intc::W`](W) writer structure"]
impl crate::Writable for IntcSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets intc to value 0"]
impl crate::Resettable for IntcSpec {}
