#[doc = "Register `low_pwr_clk` reader"]
pub type R = crate::R<LowPwrClkSpec>;
#[doc = "Register `low_pwr_clk` writer"]
pub type W = crate::W<LowPwrClkSpec>;
#[doc = "Field `lpo_clk_mux` reader - "]
pub type LpoClkMuxR = crate::FieldReader;
#[doc = "Field `lpo_clk_mux` writer - "]
pub type LpoClkMuxW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bits 0:1"]
    #[inline(always)]
    pub fn lpo_clk_mux(&self) -> LpoClkMuxR {
        LpoClkMuxR::new((self.bits & 3) as u8)
    }
}
impl W {
    #[doc = "Bits 0:1"]
    #[inline(always)]
    pub fn lpo_clk_mux(&mut self) -> LpoClkMuxW<'_, LowPwrClkSpec> {
        LpoClkMuxW::new(self, 0)
    }
}
#[doc = "low_pwr_clk register\n\nYou can [`read`](crate::Reg::read) this register and get [`low_pwr_clk::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`low_pwr_clk::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct LowPwrClkSpec;
impl crate::RegisterSpec for LowPwrClkSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`low_pwr_clk::R`](R) reader structure"]
impl crate::Readable for LowPwrClkSpec {}
#[doc = "`write(|w| ..)` method takes [`low_pwr_clk::W`](W) writer structure"]
impl crate::Writable for LowPwrClkSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets low_pwr_clk to value 0"]
impl crate::Resettable for LowPwrClkSpec {}
