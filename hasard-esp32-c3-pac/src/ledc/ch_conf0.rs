#[doc = "Register `CH%s_CONF0` reader"]
pub type R = crate::R<ChConf0Spec>;
#[doc = "Register `CH%s_CONF0` writer"]
pub type W = crate::W<ChConf0Spec>;
#[doc = "Field `TIMER_SEL` reader - reg_timer_sel_lsch0."]
pub type TimerSelR = crate::FieldReader;
#[doc = "Field `TIMER_SEL` writer - reg_timer_sel_lsch0."]
pub type TimerSelW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `SIG_OUT_EN` reader - reg_sig_out_en_lsch0."]
pub type SigOutEnR = crate::BitReader;
#[doc = "Field `SIG_OUT_EN` writer - reg_sig_out_en_lsch0."]
pub type SigOutEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `IDLE_LV` reader - reg_idle_lv_lsch0."]
pub type IdleLvR = crate::BitReader;
#[doc = "Field `IDLE_LV` writer - reg_idle_lv_lsch0."]
pub type IdleLvW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PARA_UP` writer - reg_para_up_lsch0."]
pub type ParaUpW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `OVF_NUM` reader - reg_ovf_num_lsch0."]
pub type OvfNumR = crate::FieldReader<u16>;
#[doc = "Field `OVF_NUM` writer - reg_ovf_num_lsch0."]
pub type OvfNumW<'a, REG> = crate::FieldWriter<'a, REG, 10, u16>;
#[doc = "Field `OVF_CNT_EN` reader - reg_ovf_cnt_en_lsch0."]
pub type OvfCntEnR = crate::BitReader;
#[doc = "Field `OVF_CNT_EN` writer - reg_ovf_cnt_en_lsch0."]
pub type OvfCntEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `OVF_CNT_RESET` writer - reg_ovf_cnt_reset_lsch0."]
pub type OvfCntResetW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:1 - reg_timer_sel_lsch0."]
    #[inline(always)]
    pub fn timer_sel(&self) -> TimerSelR {
        TimerSelR::new((self.bits & 3) as u8)
    }
    #[doc = "Bit 2 - reg_sig_out_en_lsch0."]
    #[inline(always)]
    pub fn sig_out_en(&self) -> SigOutEnR {
        SigOutEnR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - reg_idle_lv_lsch0."]
    #[inline(always)]
    pub fn idle_lv(&self) -> IdleLvR {
        IdleLvR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bits 5:14 - reg_ovf_num_lsch0."]
    #[inline(always)]
    pub fn ovf_num(&self) -> OvfNumR {
        OvfNumR::new(((self.bits >> 5) & 0x03ff) as u16)
    }
    #[doc = "Bit 15 - reg_ovf_cnt_en_lsch0."]
    #[inline(always)]
    pub fn ovf_cnt_en(&self) -> OvfCntEnR {
        OvfCntEnR::new(((self.bits >> 15) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:1 - reg_timer_sel_lsch0."]
    #[inline(always)]
    pub fn timer_sel(&mut self) -> TimerSelW<'_, ChConf0Spec> {
        TimerSelW::new(self, 0)
    }
    #[doc = "Bit 2 - reg_sig_out_en_lsch0."]
    #[inline(always)]
    pub fn sig_out_en(&mut self) -> SigOutEnW<'_, ChConf0Spec> {
        SigOutEnW::new(self, 2)
    }
    #[doc = "Bit 3 - reg_idle_lv_lsch0."]
    #[inline(always)]
    pub fn idle_lv(&mut self) -> IdleLvW<'_, ChConf0Spec> {
        IdleLvW::new(self, 3)
    }
    #[doc = "Bit 4 - reg_para_up_lsch0."]
    #[inline(always)]
    pub fn para_up(&mut self) -> ParaUpW<'_, ChConf0Spec> {
        ParaUpW::new(self, 4)
    }
    #[doc = "Bits 5:14 - reg_ovf_num_lsch0."]
    #[inline(always)]
    pub fn ovf_num(&mut self) -> OvfNumW<'_, ChConf0Spec> {
        OvfNumW::new(self, 5)
    }
    #[doc = "Bit 15 - reg_ovf_cnt_en_lsch0."]
    #[inline(always)]
    pub fn ovf_cnt_en(&mut self) -> OvfCntEnW<'_, ChConf0Spec> {
        OvfCntEnW::new(self, 15)
    }
    #[doc = "Bit 16 - reg_ovf_cnt_reset_lsch0."]
    #[inline(always)]
    pub fn ovf_cnt_reset(&mut self) -> OvfCntResetW<'_, ChConf0Spec> {
        OvfCntResetW::new(self, 16)
    }
}
#[doc = "LEDC_LSCH%s_CONF%s.\n\nYou can [`read`](crate::Reg::read) this register and get [`ch_conf0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ch_conf0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ChConf0Spec;
impl crate::RegisterSpec for ChConf0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ch_conf0::R`](R) reader structure"]
impl crate::Readable for ChConf0Spec {}
#[doc = "`write(|w| ..)` method takes [`ch_conf0::W`](W) writer structure"]
impl crate::Writable for ChConf0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CH%s_CONF0 to value 0"]
impl crate::Resettable for ChConf0Spec {}
