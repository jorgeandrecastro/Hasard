#[doc = "Register `timing` reader"]
pub type R = crate::R<TimingSpec>;
#[doc = "Register `timing` writer"]
pub type W = crate::W<TimingSpec>;
#[doc = "Field `scll` reader - < SCL low period"]
pub type ScllR = crate::FieldReader;
#[doc = "Field `scll` writer - < SCL low period"]
pub type ScllW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `sclh` reader - < SCL high period"]
pub type SclhR = crate::FieldReader;
#[doc = "Field `sclh` writer - < SCL high period"]
pub type SclhW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `sdadely` reader - < data hold time"]
pub type SdadelyR = crate::FieldReader;
#[doc = "Field `sdadely` writer - < data hold time"]
pub type SdadelyW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `scldely` reader - < data setup time"]
pub type ScldelyR = crate::FieldReader;
#[doc = "Field `scldely` writer - < data setup time"]
pub type ScldelyW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `psc` reader - < timing prescaler"]
pub type PscR = crate::FieldReader;
#[doc = "Field `psc` writer - < timing prescaler"]
pub type PscW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
impl R {
    #[doc = "Bits 0:7 - < SCL low period"]
    #[inline(always)]
    pub fn scll(&self) -> ScllR {
        ScllR::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - < SCL high period"]
    #[inline(always)]
    pub fn sclh(&self) -> SclhR {
        SclhR::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:19 - < data hold time"]
    #[inline(always)]
    pub fn sdadely(&self) -> SdadelyR {
        SdadelyR::new(((self.bits >> 16) & 0x0f) as u8)
    }
    #[doc = "Bits 20:23 - < data setup time"]
    #[inline(always)]
    pub fn scldely(&self) -> ScldelyR {
        ScldelyR::new(((self.bits >> 20) & 0x0f) as u8)
    }
    #[doc = "Bits 28:31 - < timing prescaler"]
    #[inline(always)]
    pub fn psc(&self) -> PscR {
        PscR::new(((self.bits >> 28) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7 - < SCL low period"]
    #[inline(always)]
    pub fn scll(&mut self) -> ScllW<'_, TimingSpec> {
        ScllW::new(self, 0)
    }
    #[doc = "Bits 8:15 - < SCL high period"]
    #[inline(always)]
    pub fn sclh(&mut self) -> SclhW<'_, TimingSpec> {
        SclhW::new(self, 8)
    }
    #[doc = "Bits 16:19 - < data hold time"]
    #[inline(always)]
    pub fn sdadely(&mut self) -> SdadelyW<'_, TimingSpec> {
        SdadelyW::new(self, 16)
    }
    #[doc = "Bits 20:23 - < data setup time"]
    #[inline(always)]
    pub fn scldely(&mut self) -> ScldelyW<'_, TimingSpec> {
        ScldelyW::new(self, 20)
    }
    #[doc = "Bits 28:31 - < timing prescaler"]
    #[inline(always)]
    pub fn psc(&mut self) -> PscW<'_, TimingSpec> {
        PscW::new(self, 28)
    }
}
#[doc = "< I2C timing register\n\nYou can [`read`](crate::Reg::read) this register and get [`timing::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timing::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TimingSpec;
impl crate::RegisterSpec for TimingSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`timing::R`](R) reader structure"]
impl crate::Readable for TimingSpec {}
#[doc = "`write(|w| ..)` method takes [`timing::W`](W) writer structure"]
impl crate::Writable for TimingSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets timing to value 0"]
impl crate::Resettable for TimingSpec {}
