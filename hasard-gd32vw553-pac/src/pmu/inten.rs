#[doc = "Register `inten` reader"]
pub type R = crate::R<IntenSpec>;
#[doc = "Register `inten` writer"]
pub type W = crate::W<IntenSpec>;
#[doc = "Field `ble_ps_fall_en` reader - < BLE power status falling edge interrupt enable"]
pub type BlePsFallEnR = crate::BitReader;
#[doc = "Field `ble_ps_fall_en` writer - < BLE power status falling edge interrupt enable"]
pub type BlePsFallEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ble_ps_rise_en` reader - < BLE power status rising edge interrupt enable"]
pub type BlePsRiseEnR = crate::BitReader;
#[doc = "Field `ble_ps_rise_en` writer - < BLE power status rising edge interrupt enable"]
pub type BlePsRiseEnW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - < BLE power status falling edge interrupt enable"]
    #[inline(always)]
    pub fn ble_ps_fall_en(&self) -> BlePsFallEnR {
        BlePsFallEnR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - < BLE power status rising edge interrupt enable"]
    #[inline(always)]
    pub fn ble_ps_rise_en(&self) -> BlePsRiseEnR {
        BlePsRiseEnR::new(((self.bits >> 1) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - < BLE power status falling edge interrupt enable"]
    #[inline(always)]
    pub fn ble_ps_fall_en(&mut self) -> BlePsFallEnW<'_, IntenSpec> {
        BlePsFallEnW::new(self, 0)
    }
    #[doc = "Bit 1 - < BLE power status rising edge interrupt enable"]
    #[inline(always)]
    pub fn ble_ps_rise_en(&mut self) -> BlePsRiseEnW<'_, IntenSpec> {
        BlePsRiseEnW::new(self, 1)
    }
}
#[doc = "< PMU BLE interrupt enable register\n\nYou can [`read`](crate::Reg::read) this register and get [`inten::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`inten::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IntenSpec;
impl crate::RegisterSpec for IntenSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`inten::R`](R) reader structure"]
impl crate::Readable for IntenSpec {}
#[doc = "`write(|w| ..)` method takes [`inten::W`](W) writer structure"]
impl crate::Writable for IntenSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets inten to value 0"]
impl crate::Resettable for IntenSpec {}
