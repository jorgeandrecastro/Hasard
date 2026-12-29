#[doc = "Register `FLASH_ACE3_SIZE` reader"]
pub type R = crate::R<FlashAce3SizeSpec>;
#[doc = "Register `FLASH_ACE3_SIZE` writer"]
pub type W = crate::W<FlashAce3SizeSpec>;
#[doc = "Field `FLASH_ACE3_SIZE` reader - reg_flash_ace3_size"]
pub type FlashAce3SizeR = crate::FieldReader<u16>;
#[doc = "Field `FLASH_ACE3_SIZE` writer - reg_flash_ace3_size"]
pub type FlashAce3SizeW<'a, REG> = crate::FieldWriter<'a, REG, 13, u16>;
impl R {
    #[doc = "Bits 0:12 - reg_flash_ace3_size"]
    #[inline(always)]
    pub fn flash_ace3_size(&self) -> FlashAce3SizeR {
        FlashAce3SizeR::new((self.bits & 0x1fff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:12 - reg_flash_ace3_size"]
    #[inline(always)]
    pub fn flash_ace3_size(&mut self) -> FlashAce3SizeW<'_, FlashAce3SizeSpec> {
        FlashAce3SizeW::new(self, 0)
    }
}
#[doc = "APB_CTRL_FLASH_ACE3_SIZE_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`flash_ace3_size::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`flash_ace3_size::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct FlashAce3SizeSpec;
impl crate::RegisterSpec for FlashAce3SizeSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`flash_ace3_size::R`](R) reader structure"]
impl crate::Readable for FlashAce3SizeSpec {}
#[doc = "`write(|w| ..)` method takes [`flash_ace3_size::W`](W) writer structure"]
impl crate::Writable for FlashAce3SizeSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets FLASH_ACE3_SIZE to value 0x0400"]
impl crate::Resettable for FlashAce3SizeSpec {
    const RESET_VALUE: u32 = 0x0400;
}
