#[doc = "Register `pwm_clk_mux` reader"]
pub type R = crate::R<PwmClkMuxSpec>;
#[doc = "Register `pwm_clk_mux` writer"]
pub type W = crate::W<PwmClkMuxSpec>;
#[doc = "Field `pwm_clk_mux` reader - "]
pub type PwmClkMuxR = crate::FieldReader;
#[doc = "Field `pwm_clk_mux` writer - "]
pub type PwmClkMuxW<'a, REG> = crate::FieldWriter<'a, REG, 6>;
impl R {
    #[doc = "Bits 0:5"]
    #[inline(always)]
    pub fn pwm_clk_mux(&self) -> PwmClkMuxR {
        PwmClkMuxR::new((self.bits & 0x3f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:5"]
    #[inline(always)]
    pub fn pwm_clk_mux(&mut self) -> PwmClkMuxW<'_, PwmClkMuxSpec> {
        PwmClkMuxW::new(self, 0)
    }
}
#[doc = "pwm_clk_mux register\n\nYou can [`read`](crate::Reg::read) this register and get [`pwm_clk_mux::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pwm_clk_mux::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PwmClkMuxSpec;
impl crate::RegisterSpec for PwmClkMuxSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pwm_clk_mux::R`](R) reader structure"]
impl crate::Readable for PwmClkMuxSpec {}
#[doc = "`write(|w| ..)` method takes [`pwm_clk_mux::W`](W) writer structure"]
impl crate::Writable for PwmClkMuxSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets pwm_clk_mux to value 0"]
impl crate::Resettable for PwmClkMuxSpec {}
