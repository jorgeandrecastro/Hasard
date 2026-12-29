#[doc = "Register `DATA_6` reader"]
pub type R = crate::R<Data6Spec>;
#[doc = "Register `DATA_6` writer"]
pub type W = crate::W<Data6Spec>;
#[doc = "Field `TX_BYTE_6` reader - In reset mode, it is acceptance code register 6 with R/W Permission. In operation mode, it stores the 6th byte of the data to be transmitted or received. In operation mode, writing writes to the transmit buffer while reading reads from the receive buffer."]
pub type TxByte6R = crate::FieldReader;
#[doc = "Field `TX_BYTE_6` writer - In reset mode, it is acceptance code register 6 with R/W Permission. In operation mode, it stores the 6th byte of the data to be transmitted or received. In operation mode, writing writes to the transmit buffer while reading reads from the receive buffer."]
pub type TxByte6W<'a, REG> = crate::FieldWriter<'a, REG, 8>;
impl R {
    #[doc = "Bits 0:7 - In reset mode, it is acceptance code register 6 with R/W Permission. In operation mode, it stores the 6th byte of the data to be transmitted or received. In operation mode, writing writes to the transmit buffer while reading reads from the receive buffer."]
    #[inline(always)]
    pub fn tx_byte_6(&self) -> TxByte6R {
        TxByte6R::new((self.bits & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7 - In reset mode, it is acceptance code register 6 with R/W Permission. In operation mode, it stores the 6th byte of the data to be transmitted or received. In operation mode, writing writes to the transmit buffer while reading reads from the receive buffer."]
    #[inline(always)]
    pub fn tx_byte_6(&mut self) -> TxByte6W<'_, Data6Spec> {
        TxByte6W::new(self, 0)
    }
}
#[doc = "Data register 6\n\nYou can [`read`](crate::Reg::read) this register and get [`data_6::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`data_6::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Data6Spec;
impl crate::RegisterSpec for Data6Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`data_6::R`](R) reader structure"]
impl crate::Readable for Data6Spec {}
#[doc = "`write(|w| ..)` method takes [`data_6::W`](W) writer structure"]
impl crate::Writable for Data6Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DATA_6 to value 0"]
impl crate::Resettable for Data6Spec {}
