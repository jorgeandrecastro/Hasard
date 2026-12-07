#[doc = "Register `auto_baudrate` reader"]
pub type R = crate::R<AutoBaudrateSpec>;
#[doc = "Field `by_start_bit` reader - Bit period of auto baudrate detection using start bit"]
pub type ByStartBitR = crate::FieldReader<u16>;
#[doc = "Field `by_five_five` reader - Bit period of auto baudrate detection using codeword 0x55"]
pub type ByFiveFiveR = crate::FieldReader<u16>;
impl R {
    #[doc = "Bits 0:15 - Bit period of auto baudrate detection using start bit"]
    #[inline(always)]
    pub fn by_start_bit(&self) -> ByStartBitR {
        ByStartBitR::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31 - Bit period of auto baudrate detection using codeword 0x55"]
    #[inline(always)]
    pub fn by_five_five(&self) -> ByFiveFiveR {
        ByFiveFiveR::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
#[doc = "Auto baudrate detection register\n\nYou can [`read`](crate::Reg::read) this register and get [`auto_baudrate::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct AutoBaudrateSpec;
impl crate::RegisterSpec for AutoBaudrateSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`auto_baudrate::R`](R) reader structure"]
impl crate::Readable for AutoBaudrateSpec {}
#[doc = "`reset()` method sets auto_baudrate to value 0"]
impl crate::Resettable for AutoBaudrateSpec {}
