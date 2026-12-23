#[doc = "Register `ctl0` reader"]
pub type R = crate::R<Ctl0Spec>;
#[doc = "Register `ctl0` writer"]
pub type W = crate::W<Ctl0Spec>;
#[doc = "Field `efsb` reader - < boot from secure boot"]
pub type EfsbR = crate::BitReader;
#[doc = "Field `efsb` writer - < boot from secure boot"]
pub type EfsbW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `efbootlk` reader - < EFUSE boot bits lock bit"]
pub type EfbootlkR = crate::BitReader;
#[doc = "Field `efbootlk` writer - < EFUSE boot bits lock bit"]
pub type EfbootlkW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `efboot1` reader - < EFUSE boot1"]
pub type Efboot1R = crate::BitReader;
#[doc = "Field `efboot1` writer - < EFUSE boot1"]
pub type Efboot1W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `swboot1` reader - < enable bit of EFUSE boot1"]
pub type Swboot1R = crate::BitReader;
#[doc = "Field `swboot1` writer - < enable bit of EFUSE boot1"]
pub type Swboot1W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `efboot0` reader - < EFUSE boot0"]
pub type Efboot0R = crate::BitReader;
#[doc = "Field `efboot0` writer - < EFUSE boot0"]
pub type Efboot0W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `swboot0` reader - < enable bit of EFUSE boot0"]
pub type Swboot0R = crate::BitReader;
#[doc = "Field `swboot0` writer - < enable bit of EFUSE boot0"]
pub type Swboot0W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - < boot from secure boot"]
    #[inline(always)]
    pub fn efsb(&self) -> EfsbR {
        EfsbR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - < EFUSE boot bits lock bit"]
    #[inline(always)]
    pub fn efbootlk(&self) -> EfbootlkR {
        EfbootlkR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - < EFUSE boot1"]
    #[inline(always)]
    pub fn efboot1(&self) -> Efboot1R {
        Efboot1R::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - < enable bit of EFUSE boot1"]
    #[inline(always)]
    pub fn swboot1(&self) -> Swboot1R {
        Swboot1R::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - < EFUSE boot0"]
    #[inline(always)]
    pub fn efboot0(&self) -> Efboot0R {
        Efboot0R::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - < enable bit of EFUSE boot0"]
    #[inline(always)]
    pub fn swboot0(&self) -> Swboot0R {
        Swboot0R::new(((self.bits >> 5) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - < boot from secure boot"]
    #[inline(always)]
    pub fn efsb(&mut self) -> EfsbW<'_, Ctl0Spec> {
        EfsbW::new(self, 0)
    }
    #[doc = "Bit 1 - < EFUSE boot bits lock bit"]
    #[inline(always)]
    pub fn efbootlk(&mut self) -> EfbootlkW<'_, Ctl0Spec> {
        EfbootlkW::new(self, 1)
    }
    #[doc = "Bit 2 - < EFUSE boot1"]
    #[inline(always)]
    pub fn efboot1(&mut self) -> Efboot1W<'_, Ctl0Spec> {
        Efboot1W::new(self, 2)
    }
    #[doc = "Bit 3 - < enable bit of EFUSE boot1"]
    #[inline(always)]
    pub fn swboot1(&mut self) -> Swboot1W<'_, Ctl0Spec> {
        Swboot1W::new(self, 3)
    }
    #[doc = "Bit 4 - < EFUSE boot0"]
    #[inline(always)]
    pub fn efboot0(&mut self) -> Efboot0W<'_, Ctl0Spec> {
        Efboot0W::new(self, 4)
    }
    #[doc = "Bit 5 - < enable bit of EFUSE boot0"]
    #[inline(always)]
    pub fn swboot0(&mut self) -> Swboot0W<'_, Ctl0Spec> {
        Swboot0W::new(self, 5)
    }
}
#[doc = "< EFUSE control 0 register\n\nYou can [`read`](crate::Reg::read) this register and get [`ctl0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctl0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ctl0Spec;
impl crate::RegisterSpec for Ctl0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ctl0::R`](R) reader structure"]
impl crate::Readable for Ctl0Spec {}
#[doc = "`write(|w| ..)` method takes [`ctl0::W`](W) writer structure"]
impl crate::Writable for Ctl0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ctl0 to value 0"]
impl crate::Resettable for Ctl0Spec {}
