#[doc = "Register `statc` reader"]
pub type R = crate::R<StatcSpec>;
#[doc = "Register `statc` writer"]
pub type W = crate::W<StatcSpec>;
#[doc = "Field `addsendc` reader - < ADDSEND flag clear"]
pub type AddsendcR = crate::BitReader;
#[doc = "Field `addsendc` writer - < ADDSEND flag clear"]
pub type AddsendcW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `nackc` reader - < not acknowledge flag clear"]
pub type NackcR = crate::BitReader;
#[doc = "Field `nackc` writer - < not acknowledge flag clear"]
pub type NackcW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `stpdetc` reader - < STPDET flag clear"]
pub type StpdetcR = crate::BitReader;
#[doc = "Field `stpdetc` writer - < STPDET flag clear"]
pub type StpdetcW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `berrc` reader - < bus error flag clear"]
pub type BerrcR = crate::BitReader;
#[doc = "Field `berrc` writer - < bus error flag clear"]
pub type BerrcW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `lostarbc` reader - < arbitration Lost flag clear"]
pub type LostarbcR = crate::BitReader;
#[doc = "Field `lostarbc` writer - < arbitration Lost flag clear"]
pub type LostarbcW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ouerrc` reader - < overrun/underrun flag clear"]
pub type OuerrcR = crate::BitReader;
#[doc = "Field `ouerrc` writer - < overrun/underrun flag clear"]
pub type OuerrcW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pecerrc` reader - < PEC error flag clear"]
pub type PecerrcR = crate::BitReader;
#[doc = "Field `pecerrc` writer - < PEC error flag clear"]
pub type PecerrcW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `timeoutc` reader - < TIMEOUT flag clear"]
pub type TimeoutcR = crate::BitReader;
#[doc = "Field `timeoutc` writer - < TIMEOUT flag clear"]
pub type TimeoutcW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `smbaltc` reader - < SMBus alert flag clear"]
pub type SmbaltcR = crate::BitReader;
#[doc = "Field `smbaltc` writer - < SMBus alert flag clear"]
pub type SmbaltcW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 3 - < ADDSEND flag clear"]
    #[inline(always)]
    pub fn addsendc(&self) -> AddsendcR {
        AddsendcR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - < not acknowledge flag clear"]
    #[inline(always)]
    pub fn nackc(&self) -> NackcR {
        NackcR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - < STPDET flag clear"]
    #[inline(always)]
    pub fn stpdetc(&self) -> StpdetcR {
        StpdetcR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 8 - < bus error flag clear"]
    #[inline(always)]
    pub fn berrc(&self) -> BerrcR {
        BerrcR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - < arbitration Lost flag clear"]
    #[inline(always)]
    pub fn lostarbc(&self) -> LostarbcR {
        LostarbcR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - < overrun/underrun flag clear"]
    #[inline(always)]
    pub fn ouerrc(&self) -> OuerrcR {
        OuerrcR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - < PEC error flag clear"]
    #[inline(always)]
    pub fn pecerrc(&self) -> PecerrcR {
        PecerrcR::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - < TIMEOUT flag clear"]
    #[inline(always)]
    pub fn timeoutc(&self) -> TimeoutcR {
        TimeoutcR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - < SMBus alert flag clear"]
    #[inline(always)]
    pub fn smbaltc(&self) -> SmbaltcR {
        SmbaltcR::new(((self.bits >> 13) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 3 - < ADDSEND flag clear"]
    #[inline(always)]
    pub fn addsendc(&mut self) -> AddsendcW<'_, StatcSpec> {
        AddsendcW::new(self, 3)
    }
    #[doc = "Bit 4 - < not acknowledge flag clear"]
    #[inline(always)]
    pub fn nackc(&mut self) -> NackcW<'_, StatcSpec> {
        NackcW::new(self, 4)
    }
    #[doc = "Bit 5 - < STPDET flag clear"]
    #[inline(always)]
    pub fn stpdetc(&mut self) -> StpdetcW<'_, StatcSpec> {
        StpdetcW::new(self, 5)
    }
    #[doc = "Bit 8 - < bus error flag clear"]
    #[inline(always)]
    pub fn berrc(&mut self) -> BerrcW<'_, StatcSpec> {
        BerrcW::new(self, 8)
    }
    #[doc = "Bit 9 - < arbitration Lost flag clear"]
    #[inline(always)]
    pub fn lostarbc(&mut self) -> LostarbcW<'_, StatcSpec> {
        LostarbcW::new(self, 9)
    }
    #[doc = "Bit 10 - < overrun/underrun flag clear"]
    #[inline(always)]
    pub fn ouerrc(&mut self) -> OuerrcW<'_, StatcSpec> {
        OuerrcW::new(self, 10)
    }
    #[doc = "Bit 11 - < PEC error flag clear"]
    #[inline(always)]
    pub fn pecerrc(&mut self) -> PecerrcW<'_, StatcSpec> {
        PecerrcW::new(self, 11)
    }
    #[doc = "Bit 12 - < TIMEOUT flag clear"]
    #[inline(always)]
    pub fn timeoutc(&mut self) -> TimeoutcW<'_, StatcSpec> {
        TimeoutcW::new(self, 12)
    }
    #[doc = "Bit 13 - < SMBus alert flag clear"]
    #[inline(always)]
    pub fn smbaltc(&mut self) -> SmbaltcW<'_, StatcSpec> {
        SmbaltcW::new(self, 13)
    }
}
#[doc = "< I2C status clear register\n\nYou can [`read`](crate::Reg::read) this register and get [`statc::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`statc::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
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
