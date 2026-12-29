#[doc = "Register `CH%s_TX_LIM` reader"]
pub type R = crate::R<ChTxLimSpec>;
#[doc = "Register `CH%s_TX_LIM` writer"]
pub type W = crate::W<ChTxLimSpec>;
#[doc = "Field `TX_LIM` reader - reg_rmt_tx_lim_ch0."]
pub type TxLimR = crate::FieldReader<u16>;
#[doc = "Field `TX_LIM` writer - reg_rmt_tx_lim_ch0."]
pub type TxLimW<'a, REG> = crate::FieldWriter<'a, REG, 9, u16>;
#[doc = "Field `TX_LOOP_NUM` reader - reg_rmt_tx_loop_num_ch0."]
pub type TxLoopNumR = crate::FieldReader<u16>;
#[doc = "Field `TX_LOOP_NUM` writer - reg_rmt_tx_loop_num_ch0."]
pub type TxLoopNumW<'a, REG> = crate::FieldWriter<'a, REG, 10, u16>;
#[doc = "Field `TX_LOOP_CNT_EN` reader - reg_rmt_tx_loop_cnt_en_ch0."]
pub type TxLoopCntEnR = crate::BitReader;
#[doc = "Field `TX_LOOP_CNT_EN` writer - reg_rmt_tx_loop_cnt_en_ch0."]
pub type TxLoopCntEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `LOOP_COUNT_RESET` writer - reg_loop_count_reset_ch0."]
pub type LoopCountResetW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:8 - reg_rmt_tx_lim_ch0."]
    #[inline(always)]
    pub fn tx_lim(&self) -> TxLimR {
        TxLimR::new((self.bits & 0x01ff) as u16)
    }
    #[doc = "Bits 9:18 - reg_rmt_tx_loop_num_ch0."]
    #[inline(always)]
    pub fn tx_loop_num(&self) -> TxLoopNumR {
        TxLoopNumR::new(((self.bits >> 9) & 0x03ff) as u16)
    }
    #[doc = "Bit 19 - reg_rmt_tx_loop_cnt_en_ch0."]
    #[inline(always)]
    pub fn tx_loop_cnt_en(&self) -> TxLoopCntEnR {
        TxLoopCntEnR::new(((self.bits >> 19) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:8 - reg_rmt_tx_lim_ch0."]
    #[inline(always)]
    pub fn tx_lim(&mut self) -> TxLimW<'_, ChTxLimSpec> {
        TxLimW::new(self, 0)
    }
    #[doc = "Bits 9:18 - reg_rmt_tx_loop_num_ch0."]
    #[inline(always)]
    pub fn tx_loop_num(&mut self) -> TxLoopNumW<'_, ChTxLimSpec> {
        TxLoopNumW::new(self, 9)
    }
    #[doc = "Bit 19 - reg_rmt_tx_loop_cnt_en_ch0."]
    #[inline(always)]
    pub fn tx_loop_cnt_en(&mut self) -> TxLoopCntEnW<'_, ChTxLimSpec> {
        TxLoopCntEnW::new(self, 19)
    }
    #[doc = "Bit 20 - reg_loop_count_reset_ch0."]
    #[inline(always)]
    pub fn loop_count_reset(&mut self) -> LoopCountResetW<'_, ChTxLimSpec> {
        LoopCountResetW::new(self, 20)
    }
}
#[doc = "RMT_CH%s_TX_LIM_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`ch_tx_lim::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ch_tx_lim::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ChTxLimSpec;
impl crate::RegisterSpec for ChTxLimSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ch_tx_lim::R`](R) reader structure"]
impl crate::Readable for ChTxLimSpec {}
#[doc = "`write(|w| ..)` method takes [`ch_tx_lim::W`](W) writer structure"]
impl crate::Writable for ChTxLimSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CH%s_TX_LIM to value 0x80"]
impl crate::Resettable for ChTxLimSpec {
    const RESET_VALUE: u32 = 0x80;
}
