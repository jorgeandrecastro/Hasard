#[doc = "Register `clk26m_div_factor` reader"]
pub type R = crate::R<Clk26mDivFactorSpec>;
#[doc = "Register `clk26m_div_factor` writer"]
pub type W = crate::W<Clk26mDivFactorSpec>;
#[doc = "Field `clk26m_div_factor` reader - "]
pub type Clk26mDivFactorR = crate::FieldReader;
#[doc = "Field `clk26m_div_factor` writer - "]
pub type Clk26mDivFactorW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bits 0:1"]
    #[inline(always)]
    pub fn clk26m_div_factor(&self) -> Clk26mDivFactorR {
        Clk26mDivFactorR::new((self.bits & 3) as u8)
    }
}
impl W {
    #[doc = "Bits 0:1"]
    #[inline(always)]
    pub fn clk26m_div_factor(&mut self) -> Clk26mDivFactorW<'_, Clk26mDivFactorSpec> {
        Clk26mDivFactorW::new(self, 0)
    }
}
#[doc = "clk26m_div_factor register\n\nYou can [`read`](crate::Reg::read) this register and get [`clk26m_div_factor::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`clk26m_div_factor::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Clk26mDivFactorSpec;
impl crate::RegisterSpec for Clk26mDivFactorSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`clk26m_div_factor::R`](R) reader structure"]
impl crate::Readable for Clk26mDivFactorSpec {}
#[doc = "`write(|w| ..)` method takes [`clk26m_div_factor::W`](W) writer structure"]
impl crate::Writable for Clk26mDivFactorSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets clk26m_div_factor to value 0"]
impl crate::Resettable for Clk26mDivFactorSpec {}
