#[doc = "Register `BLOCK_NUM` reader"]
pub type R = crate::R<BlockNumSpec>;
#[doc = "Register `BLOCK_NUM` writer"]
pub type W = crate::W<BlockNumSpec>;
#[doc = "Field `BLOCK_NUM` reader - Those bits stores the number of Plaintext/ciphertext block."]
pub type BlockNumR = crate::FieldReader<u32>;
#[doc = "Field `BLOCK_NUM` writer - Those bits stores the number of Plaintext/ciphertext block."]
pub type BlockNumW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - Those bits stores the number of Plaintext/ciphertext block."]
    #[inline(always)]
    pub fn block_num(&self) -> BlockNumR {
        BlockNumR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - Those bits stores the number of Plaintext/ciphertext block."]
    #[inline(always)]
    pub fn block_num(&mut self) -> BlockNumW<'_, BlockNumSpec> {
        BlockNumW::new(self, 0)
    }
}
#[doc = "AES block number register\n\nYou can [`read`](crate::Reg::read) this register and get [`block_num::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`block_num::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct BlockNumSpec;
impl crate::RegisterSpec for BlockNumSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`block_num::R`](R) reader structure"]
impl crate::Readable for BlockNumSpec {}
#[doc = "`write(|w| ..)` method takes [`block_num::W`](W) writer structure"]
impl crate::Writable for BlockNumSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets BLOCK_NUM to value 0"]
impl crate::Resettable for BlockNumSpec {}
