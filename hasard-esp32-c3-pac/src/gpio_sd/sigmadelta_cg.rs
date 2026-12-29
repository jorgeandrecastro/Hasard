#[doc = "Register `SIGMADELTA_CG` reader"]
pub type R = crate::R<SigmadeltaCgSpec>;
#[doc = "Register `SIGMADELTA_CG` writer"]
pub type W = crate::W<SigmadeltaCgSpec>;
#[doc = "Field `CLK_EN` reader - Clock enable bit of configuration registers for sigma delta modulation."]
pub type ClkEnR = crate::BitReader;
#[doc = "Field `CLK_EN` writer - Clock enable bit of configuration registers for sigma delta modulation."]
pub type ClkEnW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 31 - Clock enable bit of configuration registers for sigma delta modulation."]
    #[inline(always)]
    pub fn clk_en(&self) -> ClkEnR {
        ClkEnR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 31 - Clock enable bit of configuration registers for sigma delta modulation."]
    #[inline(always)]
    pub fn clk_en(&mut self) -> ClkEnW<'_, SigmadeltaCgSpec> {
        ClkEnW::new(self, 31)
    }
}
#[doc = "Clock Gating Configure Register\n\nYou can [`read`](crate::Reg::read) this register and get [`sigmadelta_cg::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`sigmadelta_cg::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SigmadeltaCgSpec;
impl crate::RegisterSpec for SigmadeltaCgSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`sigmadelta_cg::R`](R) reader structure"]
impl crate::Readable for SigmadeltaCgSpec {}
#[doc = "`write(|w| ..)` method takes [`sigmadelta_cg::W`](W) writer structure"]
impl crate::Writable for SigmadeltaCgSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets SIGMADELTA_CG to value 0"]
impl crate::Resettable for SigmadeltaCgSpec {}
