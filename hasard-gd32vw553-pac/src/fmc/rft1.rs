#[doc = "Register `rft1` reader"]
pub type R = crate::R<Rft1Spec>;
#[doc = "Register `rft1` writer"]
pub type W = crate::W<Rft1Spec>;
#[doc = "Field `wifirxgcal` reader - < the WIFI receive gain calibration value"]
pub type WifirxgcalR = crate::FieldReader;
#[doc = "Field `wifirxgcal` writer - < the WIFI receive gain calibration value"]
pub type WifirxgcalW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `efuseid` reader - < the EFUSE version ID"]
pub type EfuseidR = crate::FieldReader;
#[doc = "Field `efuseid` writer - < the EFUSE version ID"]
pub type EfuseidW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
impl R {
    #[doc = "Bits 0:3 - < the WIFI receive gain calibration value"]
    #[inline(always)]
    pub fn wifirxgcal(&self) -> WifirxgcalR {
        WifirxgcalR::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:7 - < the EFUSE version ID"]
    #[inline(always)]
    pub fn efuseid(&self) -> EfuseidR {
        EfuseidR::new(((self.bits >> 4) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:3 - < the WIFI receive gain calibration value"]
    #[inline(always)]
    pub fn wifirxgcal(&mut self) -> WifirxgcalW<'_, Rft1Spec> {
        WifirxgcalW::new(self, 0)
    }
    #[doc = "Bits 4:7 - < the EFUSE version ID"]
    #[inline(always)]
    pub fn efuseid(&mut self) -> EfuseidW<'_, Rft1Spec> {
        EfuseidW::new(self, 4)
    }
}
#[doc = "< FMC RF Trim register 1\n\nYou can [`read`](crate::Reg::read) this register and get [`rft1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rft1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Rft1Spec;
impl crate::RegisterSpec for Rft1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rft1::R`](R) reader structure"]
impl crate::Readable for Rft1Spec {}
#[doc = "`write(|w| ..)` method takes [`rft1::W`](W) writer structure"]
impl crate::Writable for Rft1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets rft1 to value 0"]
impl crate::Resettable for Rft1Spec {}
