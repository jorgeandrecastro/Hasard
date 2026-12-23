#[doc = "Register `obstat` reader"]
pub type R = crate::R<ObstatSpec>;
#[doc = "Register `obstat` writer"]
pub type W = crate::W<ObstatSpec>;
#[doc = "Field `spc` reader - < flash security protection level 1 state"]
pub type SpcR = crate::BitReader;
#[doc = "Field `spc` writer - < flash security protection level 1 state"]
pub type SpcW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `wp` reader - < flash write / erase protection state, EFUSE config 32k write protection"]
pub type WpR = crate::BitReader;
#[doc = "Field `wp` writer - < flash write / erase protection state, EFUSE config 32k write protection"]
pub type WpW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 1 - < flash security protection level 1 state"]
    #[inline(always)]
    pub fn spc(&self) -> SpcR {
        SpcR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - < flash write / erase protection state, EFUSE config 32k write protection"]
    #[inline(always)]
    pub fn wp(&self) -> WpR {
        WpR::new(((self.bits >> 2) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 1 - < flash security protection level 1 state"]
    #[inline(always)]
    pub fn spc(&mut self) -> SpcW<'_, ObstatSpec> {
        SpcW::new(self, 1)
    }
    #[doc = "Bit 2 - < flash write / erase protection state, EFUSE config 32k write protection"]
    #[inline(always)]
    pub fn wp(&mut self) -> WpW<'_, ObstatSpec> {
        WpW::new(self, 2)
    }
}
#[doc = "< FMC option byte status register\n\nYou can [`read`](crate::Reg::read) this register and get [`obstat::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`obstat::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ObstatSpec;
impl crate::RegisterSpec for ObstatSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`obstat::R`](R) reader structure"]
impl crate::Readable for ObstatSpec {}
#[doc = "`write(|w| ..)` method takes [`obstat::W`](W) writer structure"]
impl crate::Writable for ObstatSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets obstat to value 0"]
impl crate::Resettable for ObstatSpec {}
