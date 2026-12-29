#[doc = "Register `TIMER%s_CONF` reader"]
pub type R = crate::R<TimerConfSpec>;
#[doc = "Register `TIMER%s_CONF` writer"]
pub type W = crate::W<TimerConfSpec>;
#[doc = "Field `DUTY_RES` reader - reg_lstimer0_duty_res."]
pub type DutyResR = crate::FieldReader;
#[doc = "Field `DUTY_RES` writer - reg_lstimer0_duty_res."]
pub type DutyResW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `CLK_DIV` reader - reg_clk_div_lstimer0."]
pub type ClkDivR = crate::FieldReader<u32>;
#[doc = "Field `CLK_DIV` writer - reg_clk_div_lstimer0."]
pub type ClkDivW<'a, REG> = crate::FieldWriter<'a, REG, 18, u32>;
#[doc = "Field `PAUSE` reader - reg_lstimer0_pause."]
pub type PauseR = crate::BitReader;
#[doc = "Field `PAUSE` writer - reg_lstimer0_pause."]
pub type PauseW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `RST` reader - reg_lstimer0_rst."]
pub type RstR = crate::BitReader;
#[doc = "Field `RST` writer - reg_lstimer0_rst."]
pub type RstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `TICK_SEL` reader - reg_tick_sel_lstimer0."]
pub type TickSelR = crate::BitReader;
#[doc = "Field `TICK_SEL` writer - reg_tick_sel_lstimer0."]
pub type TickSelW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PARA_UP` writer - reg_lstimer0_para_up."]
pub type ParaUpW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:3 - reg_lstimer0_duty_res."]
    #[inline(always)]
    pub fn duty_res(&self) -> DutyResR {
        DutyResR::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:21 - reg_clk_div_lstimer0."]
    #[inline(always)]
    pub fn clk_div(&self) -> ClkDivR {
        ClkDivR::new((self.bits >> 4) & 0x0003_ffff)
    }
    #[doc = "Bit 22 - reg_lstimer0_pause."]
    #[inline(always)]
    pub fn pause(&self) -> PauseR {
        PauseR::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - reg_lstimer0_rst."]
    #[inline(always)]
    pub fn rst(&self) -> RstR {
        RstR::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - reg_tick_sel_lstimer0."]
    #[inline(always)]
    pub fn tick_sel(&self) -> TickSelR {
        TickSelR::new(((self.bits >> 24) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:3 - reg_lstimer0_duty_res."]
    #[inline(always)]
    pub fn duty_res(&mut self) -> DutyResW<'_, TimerConfSpec> {
        DutyResW::new(self, 0)
    }
    #[doc = "Bits 4:21 - reg_clk_div_lstimer0."]
    #[inline(always)]
    pub fn clk_div(&mut self) -> ClkDivW<'_, TimerConfSpec> {
        ClkDivW::new(self, 4)
    }
    #[doc = "Bit 22 - reg_lstimer0_pause."]
    #[inline(always)]
    pub fn pause(&mut self) -> PauseW<'_, TimerConfSpec> {
        PauseW::new(self, 22)
    }
    #[doc = "Bit 23 - reg_lstimer0_rst."]
    #[inline(always)]
    pub fn rst(&mut self) -> RstW<'_, TimerConfSpec> {
        RstW::new(self, 23)
    }
    #[doc = "Bit 24 - reg_tick_sel_lstimer0."]
    #[inline(always)]
    pub fn tick_sel(&mut self) -> TickSelW<'_, TimerConfSpec> {
        TickSelW::new(self, 24)
    }
    #[doc = "Bit 25 - reg_lstimer0_para_up."]
    #[inline(always)]
    pub fn para_up(&mut self) -> ParaUpW<'_, TimerConfSpec> {
        ParaUpW::new(self, 25)
    }
}
#[doc = "LEDC_LSTIMER%s_CONF.\n\nYou can [`read`](crate::Reg::read) this register and get [`timer_conf::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer_conf::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TimerConfSpec;
impl crate::RegisterSpec for TimerConfSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`timer_conf::R`](R) reader structure"]
impl crate::Readable for TimerConfSpec {}
#[doc = "`write(|w| ..)` method takes [`timer_conf::W`](W) writer structure"]
impl crate::Writable for TimerConfSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets TIMER%s_CONF to value 0x0080_0000"]
impl crate::Resettable for TimerConfSpec {
    const RESET_VALUE: u32 = 0x0080_0000;
}
