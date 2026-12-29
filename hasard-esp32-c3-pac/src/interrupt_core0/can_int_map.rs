#[doc = "Register `CAN_INT_MAP` reader"]
pub type R = crate::R<CanIntMapSpec>;
#[doc = "Register `CAN_INT_MAP` writer"]
pub type W = crate::W<CanIntMapSpec>;
#[doc = "Field `CAN_INT_MAP` reader - reg_core0_can_int_map"]
pub type CanIntMapR = crate::FieldReader;
#[doc = "Field `CAN_INT_MAP` writer - reg_core0_can_int_map"]
pub type CanIntMapW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
impl R {
    #[doc = "Bits 0:4 - reg_core0_can_int_map"]
    #[inline(always)]
    pub fn can_int_map(&self) -> CanIntMapR {
        CanIntMapR::new((self.bits & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:4 - reg_core0_can_int_map"]
    #[inline(always)]
    pub fn can_int_map(&mut self) -> CanIntMapW<'_, CanIntMapSpec> {
        CanIntMapW::new(self, 0)
    }
}
#[doc = "can intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`can_int_map::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`can_int_map::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CanIntMapSpec;
impl crate::RegisterSpec for CanIntMapSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`can_int_map::R`](R) reader structure"]
impl crate::Readable for CanIntMapSpec {}
#[doc = "`write(|w| ..)` method takes [`can_int_map::W`](W) writer structure"]
impl crate::Writable for CanIntMapSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CAN_INT_MAP to value 0"]
impl crate::Resettable for CanIntMapSpec {}
