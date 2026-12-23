#[doc = "Register `statc` reader"]
pub type R = crate::R<StatcSpec>;
#[doc = "Register `statc` writer"]
pub type W = crate::W<StatcSpec>;
#[doc = "Field `endfc` reader - < end of PKCAU operation flag clear"]
pub type EndfcR = crate::BitReader;
#[doc = "Field `endfc` writer - < end of PKCAU operation flag clear"]
pub type EndfcW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ramerrc` reader - < PKCAU RAM error flag clear"]
pub type RamerrcR = crate::BitReader;
#[doc = "Field `ramerrc` writer - < PKCAU RAM error flag clear"]
pub type RamerrcW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `addrerrc` reader - < address error flag clear"]
pub type AddrerrcR = crate::BitReader;
#[doc = "Field `addrerrc` writer - < address error flag clear"]
pub type AddrerrcW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 17 - < end of PKCAU operation flag clear"]
    #[inline(always)]
    pub fn endfc(&self) -> EndfcR {
        EndfcR::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 19 - < PKCAU RAM error flag clear"]
    #[inline(always)]
    pub fn ramerrc(&self) -> RamerrcR {
        RamerrcR::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - < address error flag clear"]
    #[inline(always)]
    pub fn addrerrc(&self) -> AddrerrcR {
        AddrerrcR::new(((self.bits >> 20) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 17 - < end of PKCAU operation flag clear"]
    #[inline(always)]
    pub fn endfc(&mut self) -> EndfcW<'_, StatcSpec> {
        EndfcW::new(self, 17)
    }
    #[doc = "Bit 19 - < PKCAU RAM error flag clear"]
    #[inline(always)]
    pub fn ramerrc(&mut self) -> RamerrcW<'_, StatcSpec> {
        RamerrcW::new(self, 19)
    }
    #[doc = "Bit 20 - < address error flag clear"]
    #[inline(always)]
    pub fn addrerrc(&mut self) -> AddrerrcW<'_, StatcSpec> {
        AddrerrcW::new(self, 20)
    }
}
#[doc = "< PKCAU status clear register\n\nYou can [`read`](crate::Reg::read) this register and get [`statc::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`statc::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct StatcSpec;
impl crate::RegisterSpec for StatcSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`statc::R`](R) reader structure"]
impl crate::Readable for StatcSpec {}
#[doc = "`write(|w| ..)` method takes [`statc::W`](W) writer structure"]
impl crate::Writable for StatcSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets statc to value 0"]
impl crate::Resettable for StatcSpec {}
