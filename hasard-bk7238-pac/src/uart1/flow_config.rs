#[doc = "Register `flow_config` reader"]
pub type R = crate::R<FlowConfigSpec>;
#[doc = "Register `flow_config` writer"]
pub type W = crate::W<FlowConfigSpec>;
#[doc = "Field `flow_ctrl_low_cnt` reader - "]
pub type FlowCtrlLowCntR = crate::FieldReader;
#[doc = "Field `flow_ctrl_low_cnt` writer - "]
pub type FlowCtrlLowCntW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `flow_ctrl_high_cnt` reader - "]
pub type FlowCtrlHighCntR = crate::FieldReader;
#[doc = "Field `flow_ctrl_high_cnt` writer - "]
pub type FlowCtrlHighCntW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `flow_control_en` reader - "]
pub type FlowControlEnR = crate::BitReader;
#[doc = "Field `flow_control_en` writer - "]
pub type FlowControlEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `rts_polarity_sel` reader - "]
pub type RtsPolaritySelR = crate::BitReader;
#[doc = "Field `rts_polarity_sel` writer - "]
pub type RtsPolaritySelW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `cts_polarity_sel` reader - "]
pub type CtsPolaritySelR = crate::BitReader;
#[doc = "Field `cts_polarity_sel` writer - "]
pub type CtsPolaritySelW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn flow_ctrl_low_cnt(&self) -> FlowCtrlLowCntR {
        FlowCtrlLowCntR::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15"]
    #[inline(always)]
    pub fn flow_ctrl_high_cnt(&self) -> FlowCtrlHighCntR {
        FlowCtrlHighCntR::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn flow_control_en(&self) -> FlowControlEnR {
        FlowControlEnR::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn rts_polarity_sel(&self) -> RtsPolaritySelR {
        RtsPolaritySelR::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18"]
    #[inline(always)]
    pub fn cts_polarity_sel(&self) -> CtsPolaritySelR {
        CtsPolaritySelR::new(((self.bits >> 18) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn flow_ctrl_low_cnt(&mut self) -> FlowCtrlLowCntW<'_, FlowConfigSpec> {
        FlowCtrlLowCntW::new(self, 0)
    }
    #[doc = "Bits 8:15"]
    #[inline(always)]
    pub fn flow_ctrl_high_cnt(&mut self) -> FlowCtrlHighCntW<'_, FlowConfigSpec> {
        FlowCtrlHighCntW::new(self, 8)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn flow_control_en(&mut self) -> FlowControlEnW<'_, FlowConfigSpec> {
        FlowControlEnW::new(self, 16)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn rts_polarity_sel(&mut self) -> RtsPolaritySelW<'_, FlowConfigSpec> {
        RtsPolaritySelW::new(self, 17)
    }
    #[doc = "Bit 18"]
    #[inline(always)]
    pub fn cts_polarity_sel(&mut self) -> CtsPolaritySelW<'_, FlowConfigSpec> {
        CtsPolaritySelW::new(self, 18)
    }
}
#[doc = "flow_config register\n\nYou can [`read`](crate::Reg::read) this register and get [`flow_config::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`flow_config::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct FlowConfigSpec;
impl crate::RegisterSpec for FlowConfigSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`flow_config::R`](R) reader structure"]
impl crate::Readable for FlowConfigSpec {}
#[doc = "`write(|w| ..)` method takes [`flow_config::W`](W) writer structure"]
impl crate::Writable for FlowConfigSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets flow_config to value 0"]
impl crate::Resettable for FlowConfigSpec {}
