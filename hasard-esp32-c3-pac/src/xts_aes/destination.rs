#[doc = "Register `DESTINATION` reader"]
pub type R = crate::R<DestinationSpec>;
#[doc = "Register `DESTINATION` writer"]
pub type W = crate::W<DestinationSpec>;
#[doc = "Field `DESTINATION` reader - This bit stores the destination. 0: flash(default). 1: reserved."]
pub type DestinationR = crate::BitReader;
#[doc = "Field `DESTINATION` writer - This bit stores the destination. 0: flash(default). 1: reserved."]
pub type DestinationW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - This bit stores the destination. 0: flash(default). 1: reserved."]
    #[inline(always)]
    pub fn destination(&self) -> DestinationR {
        DestinationR::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - This bit stores the destination. 0: flash(default). 1: reserved."]
    #[inline(always)]
    pub fn destination(&mut self) -> DestinationW<'_, DestinationSpec> {
        DestinationW::new(self, 0)
    }
}
#[doc = "XTS-AES destination register\n\nYou can [`read`](crate::Reg::read) this register and get [`destination::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`destination::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DestinationSpec;
impl crate::RegisterSpec for DestinationSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`destination::R`](R) reader structure"]
impl crate::Readable for DestinationSpec {}
#[doc = "`write(|w| ..)` method takes [`destination::W`](W) writer structure"]
impl crate::Writable for DestinationSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DESTINATION to value 0"]
impl crate::Resettable for DestinationSpec {}
