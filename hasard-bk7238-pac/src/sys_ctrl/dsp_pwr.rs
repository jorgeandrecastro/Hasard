#[doc = "Register `dsp_pwr` reader"]
pub type R = crate::R<DspPwrSpec>;
#[doc = "Register `dsp_pwr` writer"]
pub type W = crate::W<DspPwrSpec>;
#[doc = "Field `dsp_pwd` reader - "]
pub type DspPwdR = crate::FieldReader<u16>;
#[doc = "Field `dsp_pwd` writer - "]
pub type DspPwdW<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
impl R {
    #[doc = "Bits 0:15"]
    #[inline(always)]
    pub fn dsp_pwd(&self) -> DspPwdR {
        DspPwdR::new((self.bits & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15"]
    #[inline(always)]
    pub fn dsp_pwd(&mut self) -> DspPwdW<'_, DspPwrSpec> {
        DspPwdW::new(self, 0)
    }
}
#[doc = "dsp_pwr register\n\nYou can [`read`](crate::Reg::read) this register and get [`dsp_pwr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dsp_pwr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DspPwrSpec;
impl crate::RegisterSpec for DspPwrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dsp_pwr::R`](R) reader structure"]
impl crate::Readable for DspPwrSpec {}
#[doc = "`write(|w| ..)` method takes [`dsp_pwr::W`](W) writer structure"]
impl crate::Writable for DspPwrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets dsp_pwr to value 0"]
impl crate::Resettable for DspPwrSpec {}
