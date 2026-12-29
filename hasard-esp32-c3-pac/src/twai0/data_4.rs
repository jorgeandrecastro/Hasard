#[doc = "Register `DATA_4` reader"]
pub type R = crate::R<Data4Spec>;
#[doc = "Register `DATA_4` writer"]
pub type W = crate::W<Data4Spec>;
#[doc = "Field `TX_BYTE_4` reader - In reset mode, it is acceptance code register 4 with R/W Permission. In operation mode, it stores the 4th byte of the data to be transmitted or received. In operation mode, writing writes to the transmit buffer while reading reads from the receive buffer."]
pub type TxByte4R = crate::FieldReader;
#[doc = "Field `TX_BYTE_4` writer - In reset mode, it is acceptance code register 4 with R/W Permission. In operation mode, it stores the 4th byte of the data to be transmitted or received. In operation mode, writing writes to the transmit buffer while reading reads from the receive buffer."]
pub type TxByte4W<'a, REG> = crate::FieldWriter<'a, REG, 8>;
impl R {
    #[doc = "Bits 0:7 - In reset mode, it is acceptance code register 4 with R/W Permission. In operation mode, it stores the 4th byte of the data to be transmitted or received. In operation mode, writing writes to the transmit buffer while reading reads from the receive buffer."]
    #[inline(always)]
    pub fn tx_byte_4(&self) -> TxByte4R {
        TxByte4R::new((self.bits & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7 - In reset mode, it is acceptance code register 4 with R/W Permission. In operation mode, it stores the 4th byte of the data to be transmitted or received. In operation mode, writing writes to the transmit buffer while reading reads from the receive buffer."]
    #[inline(always)]
    pub fn tx_byte_4(&mut self) -> TxByte4W<'_, Data4Spec> {
        TxByte4W::new(self, 0)
    }
}
#[doc = "Data register 4\n\nYou can [`read`](crate::Reg::read) this register and get [`data_4::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`data_4::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Data4Spec;
impl crate::RegisterSpec for Data4Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`data_4::R`](R) reader structure"]
impl crate::Readable for Data4Spec {}
#[doc = "`write(|w| ..)` method takes [`data_4::W`](W) writer structure"]
impl crate::Writable for Data4Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DATA_4 to value 0"]
impl crate::Resettable for Data4Spec {}
