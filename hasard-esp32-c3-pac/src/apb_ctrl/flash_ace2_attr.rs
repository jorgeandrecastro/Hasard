#[doc = "Register `FLASH_ACE2_ATTR` reader"]
pub type R = crate::R<FlashAce2AttrSpec>;
#[doc = "Register `FLASH_ACE2_ATTR` writer"]
pub type W = crate::W<FlashAce2AttrSpec>;
#[doc = "Field `FLASH_ACE2_ATTR` reader - reg_flash_ace2_attr"]
pub type FlashAce2AttrR = crate::FieldReader;
#[doc = "Field `FLASH_ACE2_ATTR` writer - reg_flash_ace2_attr"]
pub type FlashAce2AttrW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bits 0:1 - reg_flash_ace2_attr"]
    #[inline(always)]
    pub fn flash_ace2_attr(&self) -> FlashAce2AttrR {
        FlashAce2AttrR::new((self.bits & 3) as u8)
    }
}
impl W {
    #[doc = "Bits 0:1 - reg_flash_ace2_attr"]
    #[inline(always)]
    pub fn flash_ace2_attr(&mut self) -> FlashAce2AttrW<'_, FlashAce2AttrSpec> {
        FlashAce2AttrW::new(self, 0)
    }
}
#[doc = "APB_CTRL_FLASH_ACE2_ATTR_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`flash_ace2_attr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`flash_ace2_attr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct FlashAce2AttrSpec;
impl crate::RegisterSpec for FlashAce2AttrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`flash_ace2_attr::R`](R) reader structure"]
impl crate::Readable for FlashAce2AttrSpec {}
#[doc = "`write(|w| ..)` method takes [`flash_ace2_attr::W`](W) writer structure"]
impl crate::Writable for FlashAce2AttrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets FLASH_ACE2_ATTR to value 0x03"]
impl crate::Resettable for FlashAce2AttrSpec {
    const RESET_VALUE: u32 = 0x03;
}
