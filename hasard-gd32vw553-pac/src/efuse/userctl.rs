#[doc = "Register `userctl` reader"]
pub type R = crate::R<UserctlSpec>;
#[doc = "Register `userctl` writer"]
pub type W = crate::W<UserctlSpec>;
#[doc = "Field `sbclk` reader - < secure boot clock source selection"]
pub type SbclkR = crate::BitReader;
#[doc = "Field `sbclk` writer - < secure boot clock source selection"]
pub type SbclkW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `loguart` reader - < secure boot log UART selection"]
pub type LoguartR = crate::BitReader;
#[doc = "Field `loguart` writer - < secure boot log UART selection"]
pub type LoguartW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `efoplk` reader - < EFUSE_FPCTL and EFUSE_USERCTL register lock bit"]
pub type EfoplkR = crate::BitReader;
#[doc = "Field `efoplk` writer - < EFUSE_FPCTL and EFUSE_USERCTL register lock bit"]
pub type EfoplkW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `aesen` reader - < lock EFUSE_AESKEY register and enable AES decrypt function"]
pub type AesenR = crate::BitReader;
#[doc = "Field `aesen` writer - < lock EFUSE_AESKEY register and enable AES decrypt function"]
pub type AesenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `udlk` reader - < EFUSE_USER_DATA register lock bit"]
pub type UdlkR = crate::BitReader;
#[doc = "Field `udlk` writer - < EFUSE_USER_DATA register lock bit"]
pub type UdlkW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - < secure boot clock source selection"]
    #[inline(always)]
    pub fn sbclk(&self) -> SbclkR {
        SbclkR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - < secure boot log UART selection"]
    #[inline(always)]
    pub fn loguart(&self) -> LoguartR {
        LoguartR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 3 - < EFUSE_FPCTL and EFUSE_USERCTL register lock bit"]
    #[inline(always)]
    pub fn efoplk(&self) -> EfoplkR {
        EfoplkR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 5 - < lock EFUSE_AESKEY register and enable AES decrypt function"]
    #[inline(always)]
    pub fn aesen(&self) -> AesenR {
        AesenR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - < EFUSE_USER_DATA register lock bit"]
    #[inline(always)]
    pub fn udlk(&self) -> UdlkR {
        UdlkR::new(((self.bits >> 6) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - < secure boot clock source selection"]
    #[inline(always)]
    pub fn sbclk(&mut self) -> SbclkW<'_, UserctlSpec> {
        SbclkW::new(self, 0)
    }
    #[doc = "Bit 1 - < secure boot log UART selection"]
    #[inline(always)]
    pub fn loguart(&mut self) -> LoguartW<'_, UserctlSpec> {
        LoguartW::new(self, 1)
    }
    #[doc = "Bit 3 - < EFUSE_FPCTL and EFUSE_USERCTL register lock bit"]
    #[inline(always)]
    pub fn efoplk(&mut self) -> EfoplkW<'_, UserctlSpec> {
        EfoplkW::new(self, 3)
    }
    #[doc = "Bit 5 - < lock EFUSE_AESKEY register and enable AES decrypt function"]
    #[inline(always)]
    pub fn aesen(&mut self) -> AesenW<'_, UserctlSpec> {
        AesenW::new(self, 5)
    }
    #[doc = "Bit 6 - < EFUSE_USER_DATA register lock bit"]
    #[inline(always)]
    pub fn udlk(&mut self) -> UdlkW<'_, UserctlSpec> {
        UdlkW::new(self, 6)
    }
}
#[doc = "< EFUSE user control register\n\nYou can [`read`](crate::Reg::read) this register and get [`userctl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`userctl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct UserctlSpec;
impl crate::RegisterSpec for UserctlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`userctl::R`](R) reader structure"]
impl crate::Readable for UserctlSpec {}
#[doc = "`write(|w| ..)` method takes [`userctl::W`](W) writer structure"]
impl crate::Writable for UserctlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets userctl to value 0"]
impl crate::Resettable for UserctlSpec {}
