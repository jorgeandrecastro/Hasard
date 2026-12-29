#[doc = "Register `TX_SIM` reader"]
pub type R = crate::R<TxSimSpec>;
#[doc = "Register `TX_SIM` writer"]
pub type W = crate::W<TxSimSpec>;
#[doc = "Field `TX_SIM_CH0` reader - reg_rmt_tx_sim_ch0."]
pub type TxSimCh0R = crate::BitReader;
#[doc = "Field `TX_SIM_CH0` writer - reg_rmt_tx_sim_ch0."]
pub type TxSimCh0W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `TX_SIM_CH1` reader - reg_rmt_tx_sim_ch1."]
pub type TxSimCh1R = crate::BitReader;
#[doc = "Field `TX_SIM_CH1` writer - reg_rmt_tx_sim_ch1."]
pub type TxSimCh1W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `TX_SIM_EN` reader - reg_rmt_tx_sim_en."]
pub type TxSimEnR = crate::BitReader;
#[doc = "Field `TX_SIM_EN` writer - reg_rmt_tx_sim_en."]
pub type TxSimEnW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - reg_rmt_tx_sim_ch0."]
    #[inline(always)]
    pub fn tx_sim_ch0(&self) -> TxSimCh0R {
        TxSimCh0R::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - reg_rmt_tx_sim_ch1."]
    #[inline(always)]
    pub fn tx_sim_ch1(&self) -> TxSimCh1R {
        TxSimCh1R::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - reg_rmt_tx_sim_en."]
    #[inline(always)]
    pub fn tx_sim_en(&self) -> TxSimEnR {
        TxSimEnR::new(((self.bits >> 2) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - reg_rmt_tx_sim_ch0."]
    #[inline(always)]
    pub fn tx_sim_ch0(&mut self) -> TxSimCh0W<'_, TxSimSpec> {
        TxSimCh0W::new(self, 0)
    }
    #[doc = "Bit 1 - reg_rmt_tx_sim_ch1."]
    #[inline(always)]
    pub fn tx_sim_ch1(&mut self) -> TxSimCh1W<'_, TxSimSpec> {
        TxSimCh1W::new(self, 1)
    }
    #[doc = "Bit 2 - reg_rmt_tx_sim_en."]
    #[inline(always)]
    pub fn tx_sim_en(&mut self) -> TxSimEnW<'_, TxSimSpec> {
        TxSimEnW::new(self, 2)
    }
}
#[doc = "RMT_TX_SIM_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`tx_sim::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tx_sim::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TxSimSpec;
impl crate::RegisterSpec for TxSimSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`tx_sim::R`](R) reader structure"]
impl crate::Readable for TxSimSpec {}
#[doc = "`write(|w| ..)` method takes [`tx_sim::W`](W) writer structure"]
impl crate::Writable for TxSimSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets TX_SIM to value 0"]
impl crate::Resettable for TxSimSpec {}
