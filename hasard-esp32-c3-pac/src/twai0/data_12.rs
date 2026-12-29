#[doc = "Register `DATA_12` reader"]
pub type R = crate::R<Data12Spec>;
#[doc = "Register `DATA_12` writer"]
pub type W = crate::W<Data12Spec>;
#[doc = "Field `TX_BYTE_12` reader - In operation mode, it stores the 12th byte of the data to be transmitted or received. In operation mode, writing writes to the transmit buffer while reading reads from the receive buffer."]
pub type TxByte12R = crate::FieldReader;
#[doc = "Field `TX_BYTE_12` writer - In operation mode, it stores the 12th byte of the data to be transmitted or received. In operation mode, writing writes to the transmit buffer while reading reads from the receive buffer."]
pub type TxByte12W<'a, REG> = crate::FieldWriter<'a, REG, 8>;
impl R {
    #[doc = "Bits 0:7 - In operation mode, it stores the 12th byte of the data to be transmitted or received. In operation mode, writing writes to the transmit buffer while reading reads from the receive buffer."]
    #[inline(always)]
    pub fn tx_byte_12(&self) -> TxByte12R {
        TxByte12R::new((self.bits & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7 - In operation mode, it stores the 12th byte of the data to be transmitted or received. In operation mode, writing writes to the transmit buffer while reading reads from the receive buffer."]
    #[inline(always)]
    pub fn tx_byte_12(&mut self) -> TxByte12W<'_, Data12Spec> {
        TxByte12W::new(self, 0)
    }
}
#[doc = "Data register 12\n\nYou can [`read`](crate::Reg::read) this register and get [`data_12::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`data_12::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Data12Spec;
impl crate::RegisterSpec for Data12Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`data_12::R`](R) reader structure"]
impl crate::Readable for Data12Spec {}
#[doc = "`write(|w| ..)` method takes [`data_12::W`](W) writer structure"]
impl crate::Writable for Data12Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DATA_12 to value 0"]
impl crate::Resettable for Data12Spec {}
