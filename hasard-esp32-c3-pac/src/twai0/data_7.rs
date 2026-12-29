#[doc = "Register `DATA_7` reader"]
pub type R = crate::R<Data7Spec>;
#[doc = "Register `DATA_7` writer"]
pub type W = crate::W<Data7Spec>;
#[doc = "Field `TX_BYTE_7` reader - In reset mode, it is acceptance code register 7 with R/W Permission. In operation mode, it stores the 7th byte of the data to be transmitted or received. In operation mode, writing writes to the transmit buffer while reading reads from the receive buffer."]
pub type TxByte7R = crate::FieldReader;
#[doc = "Field `TX_BYTE_7` writer - In reset mode, it is acceptance code register 7 with R/W Permission. In operation mode, it stores the 7th byte of the data to be transmitted or received. In operation mode, writing writes to the transmit buffer while reading reads from the receive buffer."]
pub type TxByte7W<'a, REG> = crate::FieldWriter<'a, REG, 8>;
impl R {
    #[doc = "Bits 0:7 - In reset mode, it is acceptance code register 7 with R/W Permission. In operation mode, it stores the 7th byte of the data to be transmitted or received. In operation mode, writing writes to the transmit buffer while reading reads from the receive buffer."]
    #[inline(always)]
    pub fn tx_byte_7(&self) -> TxByte7R {
        TxByte7R::new((self.bits & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7 - In reset mode, it is acceptance code register 7 with R/W Permission. In operation mode, it stores the 7th byte of the data to be transmitted or received. In operation mode, writing writes to the transmit buffer while reading reads from the receive buffer."]
    #[inline(always)]
    pub fn tx_byte_7(&mut self) -> TxByte7W<'_, Data7Spec> {
        TxByte7W::new(self, 0)
    }
}
#[doc = "Data register 7\n\nYou can [`read`](crate::Reg::read) this register and get [`data_7::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`data_7::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Data7Spec;
impl crate::RegisterSpec for Data7Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`data_7::R`](R) reader structure"]
impl crate::Readable for Data7Spec {}
#[doc = "`write(|w| ..)` method takes [`data_7::W`](W) writer structure"]
impl crate::Writable for Data7Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DATA_7 to value 0"]
impl crate::Resettable for Data7Spec {}
