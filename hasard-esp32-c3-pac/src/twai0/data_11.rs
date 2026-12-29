#[doc = "Register `DATA_11` reader"]
pub type R = crate::R<Data11Spec>;
#[doc = "Register `DATA_11` writer"]
pub type W = crate::W<Data11Spec>;
#[doc = "Field `TX_BYTE_11` reader - In operation mode, it stores the 11th byte of the data to be transmitted or received. In operation mode, writing writes to the transmit buffer while reading reads from the receive buffer."]
pub type TxByte11R = crate::FieldReader;
#[doc = "Field `TX_BYTE_11` writer - In operation mode, it stores the 11th byte of the data to be transmitted or received. In operation mode, writing writes to the transmit buffer while reading reads from the receive buffer."]
pub type TxByte11W<'a, REG> = crate::FieldWriter<'a, REG, 8>;
impl R {
    #[doc = "Bits 0:7 - In operation mode, it stores the 11th byte of the data to be transmitted or received. In operation mode, writing writes to the transmit buffer while reading reads from the receive buffer."]
    #[inline(always)]
    pub fn tx_byte_11(&self) -> TxByte11R {
        TxByte11R::new((self.bits & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7 - In operation mode, it stores the 11th byte of the data to be transmitted or received. In operation mode, writing writes to the transmit buffer while reading reads from the receive buffer."]
    #[inline(always)]
    pub fn tx_byte_11(&mut self) -> TxByte11W<'_, Data11Spec> {
        TxByte11W::new(self, 0)
    }
}
#[doc = "Data register 11\n\nYou can [`read`](crate::Reg::read) this register and get [`data_11::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`data_11::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Data11Spec;
impl crate::RegisterSpec for Data11Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`data_11::R`](R) reader structure"]
impl crate::Readable for Data11Spec {}
#[doc = "`write(|w| ..)` method takes [`data_11::W`](W) writer structure"]
impl crate::Writable for Data11Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DATA_11 to value 0"]
impl crate::Resettable for Data11Spec {}
