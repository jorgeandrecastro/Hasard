#[doc = "Register `CACHE_ENCRYPT_DECRYPT_RECORD_DISABLE` reader"]
pub type R = crate::R<CacheEncryptDecryptRecordDisableSpec>;
#[doc = "Register `CACHE_ENCRYPT_DECRYPT_RECORD_DISABLE` writer"]
pub type W = crate::W<CacheEncryptDecryptRecordDisableSpec>;
#[doc = "Field `RECORD_DISABLE_DB_ENCRYPT` reader - Reserved."]
pub type RecordDisableDbEncryptR = crate::BitReader;
#[doc = "Field `RECORD_DISABLE_DB_ENCRYPT` writer - Reserved."]
pub type RecordDisableDbEncryptW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `RECORD_DISABLE_G0CB_DECRYPT` reader - Reserved."]
pub type RecordDisableG0cbDecryptR = crate::BitReader;
#[doc = "Field `RECORD_DISABLE_G0CB_DECRYPT` writer - Reserved."]
pub type RecordDisableG0cbDecryptW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - Reserved."]
    #[inline(always)]
    pub fn record_disable_db_encrypt(&self) -> RecordDisableDbEncryptR {
        RecordDisableDbEncryptR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Reserved."]
    #[inline(always)]
    pub fn record_disable_g0cb_decrypt(&self) -> RecordDisableG0cbDecryptR {
        RecordDisableG0cbDecryptR::new(((self.bits >> 1) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Reserved."]
    #[inline(always)]
    pub fn record_disable_db_encrypt(&mut self) -> RecordDisableDbEncryptW<'_, CacheEncryptDecryptRecordDisableSpec> {
        RecordDisableDbEncryptW::new(self, 0)
    }
    #[doc = "Bit 1 - Reserved."]
    #[inline(always)]
    pub fn record_disable_g0cb_decrypt(
        &mut self,
    ) -> RecordDisableG0cbDecryptW<'_, CacheEncryptDecryptRecordDisableSpec> {
        RecordDisableG0cbDecryptW::new(self, 1)
    }
}
#[doc = "This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`cache_encrypt_decrypt_record_disable::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cache_encrypt_decrypt_record_disable::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CacheEncryptDecryptRecordDisableSpec;
impl crate::RegisterSpec for CacheEncryptDecryptRecordDisableSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cache_encrypt_decrypt_record_disable::R`](R) reader structure"]
impl crate::Readable for CacheEncryptDecryptRecordDisableSpec {}
#[doc = "`write(|w| ..)` method takes [`cache_encrypt_decrypt_record_disable::W`](W) writer structure"]
impl crate::Writable for CacheEncryptDecryptRecordDisableSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CACHE_ENCRYPT_DECRYPT_RECORD_DISABLE to value 0"]
impl crate::Resettable for CacheEncryptDecryptRecordDisableSpec {}
