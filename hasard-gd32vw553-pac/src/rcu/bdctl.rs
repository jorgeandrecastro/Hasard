#[doc = "Register `bdctl` reader"]
pub type R = crate::R<BdctlSpec>;
#[doc = "Register `bdctl` writer"]
pub type W = crate::W<BdctlSpec>;
#[doc = "Field `lxtalen` reader - < LXTAL enable"]
pub type LxtalenR = crate::BitReader;
#[doc = "Field `lxtalen` writer - < LXTAL enable"]
pub type LxtalenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `lxtalstb` reader - < low speed crystal oscillator stabilization flag"]
pub type LxtalstbR = crate::BitReader;
#[doc = "Field `lxtalstb` writer - < low speed crystal oscillator stabilization flag"]
pub type LxtalstbW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `lxtalbps` reader - < LXTAL bypass mode enable"]
pub type LxtalbpsR = crate::BitReader;
#[doc = "Field `lxtalbps` writer - < LXTAL bypass mode enable"]
pub type LxtalbpsW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `lxtaldri` reader - < LXTAL drive capability"]
pub type LxtaldriR = crate::FieldReader;
#[doc = "Field `lxtaldri` writer - < LXTAL drive capability"]
pub type LxtaldriW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `rtcsrc` reader - < RTC clock entry selection"]
pub type RtcsrcR = crate::FieldReader;
#[doc = "Field `rtcsrc` writer - < RTC clock entry selection"]
pub type RtcsrcW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `rtcen` reader - < RTC clock enable"]
pub type RtcenR = crate::BitReader;
#[doc = "Field `rtcen` writer - < RTC clock enable"]
pub type RtcenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `bkprst` reader - < backup domain reset"]
pub type BkprstR = crate::BitReader;
#[doc = "Field `bkprst` writer - < backup domain reset"]
pub type BkprstW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - < LXTAL enable"]
    #[inline(always)]
    pub fn lxtalen(&self) -> LxtalenR {
        LxtalenR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - < low speed crystal oscillator stabilization flag"]
    #[inline(always)]
    pub fn lxtalstb(&self) -> LxtalstbR {
        LxtalstbR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - < LXTAL bypass mode enable"]
    #[inline(always)]
    pub fn lxtalbps(&self) -> LxtalbpsR {
        LxtalbpsR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bits 3:4 - < LXTAL drive capability"]
    #[inline(always)]
    pub fn lxtaldri(&self) -> LxtaldriR {
        LxtaldriR::new(((self.bits >> 3) & 3) as u8)
    }
    #[doc = "Bits 8:9 - < RTC clock entry selection"]
    #[inline(always)]
    pub fn rtcsrc(&self) -> RtcsrcR {
        RtcsrcR::new(((self.bits >> 8) & 3) as u8)
    }
    #[doc = "Bit 15 - < RTC clock enable"]
    #[inline(always)]
    pub fn rtcen(&self) -> RtcenR {
        RtcenR::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - < backup domain reset"]
    #[inline(always)]
    pub fn bkprst(&self) -> BkprstR {
        BkprstR::new(((self.bits >> 16) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - < LXTAL enable"]
    #[inline(always)]
    pub fn lxtalen(&mut self) -> LxtalenW<'_, BdctlSpec> {
        LxtalenW::new(self, 0)
    }
    #[doc = "Bit 1 - < low speed crystal oscillator stabilization flag"]
    #[inline(always)]
    pub fn lxtalstb(&mut self) -> LxtalstbW<'_, BdctlSpec> {
        LxtalstbW::new(self, 1)
    }
    #[doc = "Bit 2 - < LXTAL bypass mode enable"]
    #[inline(always)]
    pub fn lxtalbps(&mut self) -> LxtalbpsW<'_, BdctlSpec> {
        LxtalbpsW::new(self, 2)
    }
    #[doc = "Bits 3:4 - < LXTAL drive capability"]
    #[inline(always)]
    pub fn lxtaldri(&mut self) -> LxtaldriW<'_, BdctlSpec> {
        LxtaldriW::new(self, 3)
    }
    #[doc = "Bits 8:9 - < RTC clock entry selection"]
    #[inline(always)]
    pub fn rtcsrc(&mut self) -> RtcsrcW<'_, BdctlSpec> {
        RtcsrcW::new(self, 8)
    }
    #[doc = "Bit 15 - < RTC clock enable"]
    #[inline(always)]
    pub fn rtcen(&mut self) -> RtcenW<'_, BdctlSpec> {
        RtcenW::new(self, 15)
    }
    #[doc = "Bit 16 - < backup domain reset"]
    #[inline(always)]
    pub fn bkprst(&mut self) -> BkprstW<'_, BdctlSpec> {
        BkprstW::new(self, 16)
    }
}
#[doc = "< backup domain control register\n\nYou can [`read`](crate::Reg::read) this register and get [`bdctl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bdctl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct BdctlSpec;
impl crate::RegisterSpec for BdctlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`bdctl::R`](R) reader structure"]
impl crate::Readable for BdctlSpec {}
#[doc = "`write(|w| ..)` method takes [`bdctl::W`](W) writer structure"]
impl crate::Writable for BdctlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets bdctl to value 0"]
impl crate::Resettable for BdctlSpec {}
