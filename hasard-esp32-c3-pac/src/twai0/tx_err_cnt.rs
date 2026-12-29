#[doc = "Register `TX_ERR_CNT` reader"]
pub type R = crate::R<TxErrCntSpec>;
#[doc = "Register `TX_ERR_CNT` writer"]
pub type W = crate::W<TxErrCntSpec>;
#[doc = "Field `TX_ERR_CNT` reader - The TX error counter register, reflects value changes under transmission status."]
pub type TxErrCntR = crate::FieldReader;
#[doc = "Field `TX_ERR_CNT` writer - The TX error counter register, reflects value changes under transmission status."]
pub type TxErrCntW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
impl R {
    #[doc = "Bits 0:7 - The TX error counter register, reflects value changes under transmission status."]
    #[inline(always)]
    pub fn tx_err_cnt(&self) -> TxErrCntR {
        TxErrCntR::new((self.bits & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7 - The TX error counter register, reflects value changes under transmission status."]
    #[inline(always)]
    pub fn tx_err_cnt(&mut self) -> TxErrCntW<'_, TxErrCntSpec> {
        TxErrCntW::new(self, 0)
    }
}
#[doc = "Transmit Error Counter Register\n\nYou can [`read`](crate::Reg::read) this register and get [`tx_err_cnt::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tx_err_cnt::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TxErrCntSpec;
impl crate::RegisterSpec for TxErrCntSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`tx_err_cnt::R`](R) reader structure"]
impl crate::Readable for TxErrCntSpec {}
#[doc = "`write(|w| ..)` method takes [`tx_err_cnt::W`](W) writer structure"]
impl crate::Writable for TxErrCntSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets TX_ERR_CNT to value 0"]
impl crate::Resettable for TxErrCntSpec {}
