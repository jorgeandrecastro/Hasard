#[doc = "Register `DATA_10` reader"]
pub type R = crate::R<Data10Spec>;
#[doc = "Register `DATA_10` writer"]
pub type W = crate::W<Data10Spec>;
#[doc = "Field `TX_BYTE_10` reader - In operation mode, it stores the 10th byte of the data to be transmitted or received. In operation mode, writing writes to the transmit buffer while reading reads from the receive buffer."]
pub type TxByte10R = crate::FieldReader;
#[doc = "Field `TX_BYTE_10` writer - In operation mode, it stores the 10th byte of the data to be transmitted or received. In operation mode, writing writes to the transmit buffer while reading reads from the receive buffer."]
pub type TxByte10W<'a, REG> = crate::FieldWriter<'a, REG, 8>;
impl R {
    #[doc = "Bits 0:7 - In operation mode, it stores the 10th byte of the data to be transmitted or received. In operation mode, writing writes to the transmit buffer while reading reads from the receive buffer."]
    #[inline(always)]
    pub fn tx_byte_10(&self) -> TxByte10R {
        TxByte10R::new((self.bits & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7 - In operation mode, it stores the 10th byte of the data to be transmitted or received. In operation mode, writing writes to the transmit buffer while reading reads from the receive buffer."]
    #[inline(always)]
    pub fn tx_byte_10(&mut self) -> TxByte10W<'_, Data10Spec> {
        TxByte10W::new(self, 0)
    }
}
#[doc = "Data register 10\n\nYou can [`read`](crate::Reg::read) this register and get [`data_10::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`data_10::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Data10Spec;
impl crate::RegisterSpec for Data10Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`data_10::R`](R) reader structure"]
impl crate::Readable for Data10Spec {}
#[doc = "`write(|w| ..)` method takes [`data_10::W`](W) writer structure"]
impl crate::Writable for Data10Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DATA_10 to value 0"]
impl crate::Resettable for Data10Spec {}
