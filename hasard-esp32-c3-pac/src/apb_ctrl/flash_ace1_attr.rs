#[doc = "Register `FLASH_ACE1_ATTR` reader"]
pub type R = crate::R<FlashAce1AttrSpec>;
#[doc = "Register `FLASH_ACE1_ATTR` writer"]
pub type W = crate::W<FlashAce1AttrSpec>;
#[doc = "Field `FLASH_ACE1_ATTR` reader - reg_flash_ace1_attr"]
pub type FlashAce1AttrR = crate::FieldReader;
#[doc = "Field `FLASH_ACE1_ATTR` writer - reg_flash_ace1_attr"]
pub type FlashAce1AttrW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bits 0:1 - reg_flash_ace1_attr"]
    #[inline(always)]
    pub fn flash_ace1_attr(&self) -> FlashAce1AttrR {
        FlashAce1AttrR::new((self.bits & 3) as u8)
    }
}
impl W {
    #[doc = "Bits 0:1 - reg_flash_ace1_attr"]
    #[inline(always)]
    pub fn flash_ace1_attr(&mut self) -> FlashAce1AttrW<'_, FlashAce1AttrSpec> {
        FlashAce1AttrW::new(self, 0)
    }
}
#[doc = "APB_CTRL_FLASH_ACE1_ATTR_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`flash_ace1_attr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`flash_ace1_attr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct FlashAce1AttrSpec;
impl crate::RegisterSpec for FlashAce1AttrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`flash_ace1_attr::R`](R) reader structure"]
impl crate::Readable for FlashAce1AttrSpec {}
#[doc = "`write(|w| ..)` method takes [`flash_ace1_attr::W`](W) writer structure"]
impl crate::Writable for FlashAce1AttrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets FLASH_ACE1_ATTR to value 0x03"]
impl crate::Resettable for FlashAce1AttrSpec {
    const RESET_VALUE: u32 = 0x03;
}
