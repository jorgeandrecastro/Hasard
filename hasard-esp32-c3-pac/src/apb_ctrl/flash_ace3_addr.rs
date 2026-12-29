#[doc = "Register `FLASH_ACE3_ADDR` reader"]
pub type R = crate::R<FlashAce3AddrSpec>;
#[doc = "Register `FLASH_ACE3_ADDR` writer"]
pub type W = crate::W<FlashAce3AddrSpec>;
#[doc = "Field `S` reader - reg_flash_ace3_addr_s"]
pub type SR = crate::FieldReader<u32>;
#[doc = "Field `S` writer - reg_flash_ace3_addr_s"]
pub type SW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - reg_flash_ace3_addr_s"]
    #[inline(always)]
    pub fn s(&self) -> SR {
        SR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - reg_flash_ace3_addr_s"]
    #[inline(always)]
    pub fn s(&mut self) -> SW<'_, FlashAce3AddrSpec> {
        SW::new(self, 0)
    }
}
#[doc = "APB_CTRL_FLASH_ACE3_ADDR_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`flash_ace3_addr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`flash_ace3_addr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct FlashAce3AddrSpec;
impl crate::RegisterSpec for FlashAce3AddrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`flash_ace3_addr::R`](R) reader structure"]
impl crate::Readable for FlashAce3AddrSpec {}
#[doc = "`write(|w| ..)` method takes [`flash_ace3_addr::W`](W) writer structure"]
impl crate::Writable for FlashAce3AddrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets FLASH_ACE3_ADDR to value 0x00c0_0000"]
impl crate::Resettable for FlashAce3AddrSpec {
    const RESET_VALUE: u32 = 0x00c0_0000;
}
