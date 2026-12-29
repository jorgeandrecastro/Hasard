#[doc = "Register `DATA_5` reader"]
pub type R = crate::R<Data5Spec>;
#[doc = "Register `DATA_5` writer"]
pub type W = crate::W<Data5Spec>;
#[doc = "Field `TX_BYTE_5` reader - In reset mode, it is acceptance code register 5 with R/W Permission. In operation mode, it stores the 5th byte of the data to be transmitted or received. In operation mode, writing writes to the transmit buffer while reading reads from the receive buffer."]
pub type TxByte5R = crate::FieldReader;
#[doc = "Field `TX_BYTE_5` writer - In reset mode, it is acceptance code register 5 with R/W Permission. In operation mode, it stores the 5th byte of the data to be transmitted or received. In operation mode, writing writes to the transmit buffer while reading reads from the receive buffer."]
pub type TxByte5W<'a, REG> = crate::FieldWriter<'a, REG, 8>;
impl R {
    #[doc = "Bits 0:7 - In reset mode, it is acceptance code register 5 with R/W Permission. In operation mode, it stores the 5th byte of the data to be transmitted or received. In operation mode, writing writes to the transmit buffer while reading reads from the receive buffer."]
    #[inline(always)]
    pub fn tx_byte_5(&self) -> TxByte5R {
        TxByte5R::new((self.bits & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7 - In reset mode, it is acceptance code register 5 with R/W Permission. In operation mode, it stores the 5th byte of the data to be transmitted or received. In operation mode, writing writes to the transmit buffer while reading reads from the receive buffer."]
    #[inline(always)]
    pub fn tx_byte_5(&mut self) -> TxByte5W<'_, Data5Spec> {
        TxByte5W::new(self, 0)
    }
}
#[doc = "Data register 5\n\nYou can [`read`](crate::Reg::read) this register and get [`data_5::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`data_5::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Data5Spec;
impl crate::RegisterSpec for Data5Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`data_5::R`](R) reader structure"]
impl crate::Readable for Data5Spec {}
#[doc = "`write(|w| ..)` method takes [`data_5::W`](W) writer structure"]
impl crate::Writable for Data5Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DATA_5 to value 0"]
impl crate::Resettable for Data5Spec {}
