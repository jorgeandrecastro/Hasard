#[doc = "Register `FLASH_ACE0_SIZE` reader"]
pub type R = crate::R<FlashAce0SizeSpec>;
#[doc = "Register `FLASH_ACE0_SIZE` writer"]
pub type W = crate::W<FlashAce0SizeSpec>;
#[doc = "Field `FLASH_ACE0_SIZE` reader - reg_flash_ace0_size"]
pub type FlashAce0SizeR = crate::FieldReader<u16>;
#[doc = "Field `FLASH_ACE0_SIZE` writer - reg_flash_ace0_size"]
pub type FlashAce0SizeW<'a, REG> = crate::FieldWriter<'a, REG, 13, u16>;
impl R {
    #[doc = "Bits 0:12 - reg_flash_ace0_size"]
    #[inline(always)]
    pub fn flash_ace0_size(&self) -> FlashAce0SizeR {
        FlashAce0SizeR::new((self.bits & 0x1fff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:12 - reg_flash_ace0_size"]
    #[inline(always)]
    pub fn flash_ace0_size(&mut self) -> FlashAce0SizeW<'_, FlashAce0SizeSpec> {
        FlashAce0SizeW::new(self, 0)
    }
}
#[doc = "APB_CTRL_FLASH_ACE0_SIZE_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`flash_ace0_size::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`flash_ace0_size::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct FlashAce0SizeSpec;
impl crate::RegisterSpec for FlashAce0SizeSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`flash_ace0_size::R`](R) reader structure"]
impl crate::Readable for FlashAce0SizeSpec {}
#[doc = "`write(|w| ..)` method takes [`flash_ace0_size::W`](W) writer structure"]
impl crate::Writable for FlashAce0SizeSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets FLASH_ACE0_SIZE to value 0x0400"]
impl crate::Resettable for FlashAce0SizeSpec {
    const RESET_VALUE: u32 = 0x0400;
}
