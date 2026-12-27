#[doc = "Register `analog_state` reader"]
pub type R = crate::R<AnalogStateSpec>;
#[doc = "Register `analog_state` writer"]
pub type W = crate::W<AnalogStateSpec>;
#[doc = "Field `analog_state` reader - "]
pub type AnalogStateR = crate::FieldReader;
#[doc = "Field `analog_state` writer - "]
pub type AnalogStateW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `dpll_unlock_state_bit` reader - "]
pub type DpllUnlockStateBitR = crate::BitReader;
#[doc = "Field `dpll_unlock_state_bit` writer - "]
pub type DpllUnlockStateBitW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn analog_state(&self) -> AnalogStateR {
        AnalogStateR::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn dpll_unlock_state_bit(&self) -> DpllUnlockStateBitR {
        DpllUnlockStateBitR::new(((self.bits >> 15) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn analog_state(&mut self) -> AnalogStateW<'_, AnalogStateSpec> {
        AnalogStateW::new(self, 0)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn dpll_unlock_state_bit(&mut self) -> DpllUnlockStateBitW<'_, AnalogStateSpec> {
        DpllUnlockStateBitW::new(self, 15)
    }
}
#[doc = "analog_state register\n\nYou can [`read`](crate::Reg::read) this register and get [`analog_state::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`analog_state::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct AnalogStateSpec;
impl crate::RegisterSpec for AnalogStateSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`analog_state::R`](R) reader structure"]
impl crate::Readable for AnalogStateSpec {}
#[doc = "`write(|w| ..)` method takes [`analog_state::W`](W) writer structure"]
impl crate::Writable for AnalogStateSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets analog_state to value 0"]
impl crate::Resettable for AnalogStateSpec {}
