#[doc = "Register `vkey` reader"]
pub type R = crate::R<VkeySpec>;
#[doc = "Register `vkey` writer"]
pub type W = crate::W<VkeySpec>;
#[doc = "Field `key` reader - < RCU_DSV key register"]
pub type KeyR = crate::FieldReader<u32>;
#[doc = "Field `key` writer - < RCU_DSV key register"]
pub type KeyW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - < RCU_DSV key register"]
    #[inline(always)]
    pub fn key(&self) -> KeyR {
        KeyR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - < RCU_DSV key register"]
    #[inline(always)]
    pub fn key(&mut self) -> KeyW<'_, VkeySpec> {
        KeyW::new(self, 0)
    }
}
#[doc = "< voltage key register\n\nYou can [`read`](crate::Reg::read) this register and get [`vkey::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`vkey::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct VkeySpec;
impl crate::RegisterSpec for VkeySpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`vkey::R`](R) reader structure"]
impl crate::Readable for VkeySpec {}
#[doc = "`write(|w| ..)` method takes [`vkey::W`](W) writer structure"]
impl crate::Writable for VkeySpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets vkey to value 0"]
impl crate::Resettable for VkeySpec {}
