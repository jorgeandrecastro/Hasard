#[doc = "Register `cpsctl` reader"]
pub type R = crate::R<CpsctlSpec>;
#[doc = "Register `cpsctl` writer"]
pub type W = crate::W<CpsctlSpec>;
#[doc = "Field `cps_en` reader - < Compensation cell power-down"]
pub type CpsEnR = crate::BitReader;
#[doc = "Field `cps_en` writer - < Compensation cell power-down"]
pub type CpsEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `cps_rdy` reader - < Compensation cell ready flag"]
pub type CpsRdyR = crate::BitReader;
#[doc = "Field `cps_rdy` writer - < Compensation cell ready flag"]
pub type CpsRdyW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - < Compensation cell power-down"]
    #[inline(always)]
    pub fn cps_en(&self) -> CpsEnR {
        CpsEnR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 8 - < Compensation cell ready flag"]
    #[inline(always)]
    pub fn cps_rdy(&self) -> CpsRdyR {
        CpsRdyR::new(((self.bits >> 8) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - < Compensation cell power-down"]
    #[inline(always)]
    pub fn cps_en(&mut self) -> CpsEnW<'_, CpsctlSpec> {
        CpsEnW::new(self, 0)
    }
    #[doc = "Bit 8 - < Compensation cell ready flag"]
    #[inline(always)]
    pub fn cps_rdy(&mut self) -> CpsRdyW<'_, CpsctlSpec> {
        CpsRdyW::new(self, 8)
    }
}
#[doc = "< I/O compensation control register\n\nYou can [`read`](crate::Reg::read) this register and get [`cpsctl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cpsctl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CpsctlSpec;
impl crate::RegisterSpec for CpsctlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cpsctl::R`](R) reader structure"]
impl crate::Readable for CpsctlSpec {}
#[doc = "`write(|w| ..)` method takes [`cpsctl::W`](W) writer structure"]
impl crate::Writable for CpsctlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets cpsctl to value 0"]
impl crate::Resettable for CpsctlSpec {}
