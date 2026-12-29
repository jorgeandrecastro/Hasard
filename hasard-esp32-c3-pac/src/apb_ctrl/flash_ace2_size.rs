#[doc = "Register `FLASH_ACE2_SIZE` reader"]
pub type R = crate::R<FlashAce2SizeSpec>;
#[doc = "Register `FLASH_ACE2_SIZE` writer"]
pub type W = crate::W<FlashAce2SizeSpec>;
#[doc = "Field `FLASH_ACE2_SIZE` reader - reg_flash_ace2_size"]
pub type FlashAce2SizeR = crate::FieldReader<u16>;
#[doc = "Field `FLASH_ACE2_SIZE` writer - reg_flash_ace2_size"]
pub type FlashAce2SizeW<'a, REG> = crate::FieldWriter<'a, REG, 13, u16>;
impl R {
    #[doc = "Bits 0:12 - reg_flash_ace2_size"]
    #[inline(always)]
    pub fn flash_ace2_size(&self) -> FlashAce2SizeR {
        FlashAce2SizeR::new((self.bits & 0x1fff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:12 - reg_flash_ace2_size"]
    #[inline(always)]
    pub fn flash_ace2_size(&mut self) -> FlashAce2SizeW<'_, FlashAce2SizeSpec> {
        FlashAce2SizeW::new(self, 0)
    }
}
#[doc = "APB_CTRL_FLASH_ACE2_SIZE_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`flash_ace2_size::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`flash_ace2_size::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct FlashAce2SizeSpec;
impl crate::RegisterSpec for FlashAce2SizeSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`flash_ace2_size::R`](R) reader structure"]
impl crate::Readable for FlashAce2SizeSpec {}
#[doc = "`write(|w| ..)` method takes [`flash_ace2_size::W`](W) writer structure"]
impl crate::Writable for FlashAce2SizeSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets FLASH_ACE2_SIZE to value 0x0400"]
impl crate::Resettable for FlashAce2SizeSpec {
    const RESET_VALUE: u32 = 0x0400;
}
