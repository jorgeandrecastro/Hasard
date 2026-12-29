#[doc = "Register `RXFIFO_START_ADDR` reader"]
pub type R = crate::R<RxfifoStartAddrSpec>;
#[doc = "Field `RXFIFO_START_ADDR` reader - reg_rxfifo_start_addr."]
pub type RxfifoStartAddrR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - reg_rxfifo_start_addr."]
    #[inline(always)]
    pub fn rxfifo_start_addr(&self) -> RxfifoStartAddrR {
        RxfifoStartAddrR::new(self.bits)
    }
}
#[doc = "I2C_RXFIFO_START_ADDR_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`rxfifo_start_addr::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RxfifoStartAddrSpec;
impl crate::RegisterSpec for RxfifoStartAddrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rxfifo_start_addr::R`](R) reader structure"]
impl crate::Readable for RxfifoStartAddrSpec {}
#[doc = "`reset()` method sets RXFIFO_START_ADDR to value 0"]
impl crate::Resettable for RxfifoStartAddrSpec {}
