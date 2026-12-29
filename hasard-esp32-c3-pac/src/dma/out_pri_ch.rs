#[doc = "Register `OUT_PRI_CH%s` reader"]
pub type R = crate::R<OutPriChSpec>;
#[doc = "Register `OUT_PRI_CH%s` writer"]
pub type W = crate::W<OutPriChSpec>;
#[doc = "Field `TX_PRI` reader - The priority of Tx channel 0. The larger of the value, the higher of the priority."]
pub type TxPriR = crate::FieldReader;
#[doc = "Field `TX_PRI` writer - The priority of Tx channel 0. The larger of the value, the higher of the priority."]
pub type TxPriW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
impl R {
    #[doc = "Bits 0:3 - The priority of Tx channel 0. The larger of the value, the higher of the priority."]
    #[inline(always)]
    pub fn tx_pri(&self) -> TxPriR {
        TxPriR::new((self.bits & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:3 - The priority of Tx channel 0. The larger of the value, the higher of the priority."]
    #[inline(always)]
    pub fn tx_pri(&mut self) -> TxPriW<'_, OutPriChSpec> {
        TxPriW::new(self, 0)
    }
}
#[doc = "DMA_OUT_PRI_CH%s_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`out_pri_ch::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`out_pri_ch::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct OutPriChSpec;
impl crate::RegisterSpec for OutPriChSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`out_pri_ch::R`](R) reader structure"]
impl crate::Readable for OutPriChSpec {}
#[doc = "`write(|w| ..)` method takes [`out_pri_ch::W`](W) writer structure"]
impl crate::Writable for OutPriChSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets OUT_PRI_CH%s to value 0"]
impl crate::Resettable for OutPriChSpec {}
