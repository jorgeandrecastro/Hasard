#[doc = "Register `FLASH_ACE3_ATTR` reader"]
pub type R = crate::R<FlashAce3AttrSpec>;
#[doc = "Register `FLASH_ACE3_ATTR` writer"]
pub type W = crate::W<FlashAce3AttrSpec>;
#[doc = "Field `FLASH_ACE3_ATTR` reader - reg_flash_ace3_attr"]
pub type FlashAce3AttrR = crate::FieldReader;
#[doc = "Field `FLASH_ACE3_ATTR` writer - reg_flash_ace3_attr"]
pub type FlashAce3AttrW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bits 0:1 - reg_flash_ace3_attr"]
    #[inline(always)]
    pub fn flash_ace3_attr(&self) -> FlashAce3AttrR {
        FlashAce3AttrR::new((self.bits & 3) as u8)
    }
}
impl W {
    #[doc = "Bits 0:1 - reg_flash_ace3_attr"]
    #[inline(always)]
    pub fn flash_ace3_attr(&mut self) -> FlashAce3AttrW<'_, FlashAce3AttrSpec> {
        FlashAce3AttrW::new(self, 0)
    }
}
#[doc = "APB_CTRL_FLASH_ACE3_ATTR_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`flash_ace3_attr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`flash_ace3_attr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct FlashAce3AttrSpec;
impl crate::RegisterSpec for FlashAce3AttrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`flash_ace3_attr::R`](R) reader structure"]
impl crate::Readable for FlashAce3AttrSpec {}
#[doc = "`write(|w| ..)` method takes [`flash_ace3_attr::W`](W) writer structure"]
impl crate::Writable for FlashAce3AttrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets FLASH_ACE3_ATTR to value 0x03"]
impl crate::Resettable for FlashAce3AttrSpec {
    const RESET_VALUE: u32 = 0x03;
}
