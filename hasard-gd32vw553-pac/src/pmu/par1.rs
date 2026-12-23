#[doc = "Register `par1` reader"]
pub type R = crate::R<Par1Spec>;
#[doc = "Register `par1` writer"]
pub type W = crate::W<Par1Spec>;
#[doc = "Field `twk_sram1` reader - < wakeup time of SRAM1 domain"]
pub type TwkSram1R = crate::FieldReader;
#[doc = "Field `twk_sram1` writer - < wakeup time of SRAM1 domain"]
pub type TwkSram1W<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `twk_sram2` reader - < wakeup time of SRAM2 domain"]
pub type TwkSram2R = crate::FieldReader;
#[doc = "Field `twk_sram2` writer - < wakeup time of SRAM2 domain"]
pub type TwkSram2W<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `twk_sram3` reader - < wakeup time of SRAM3 domain"]
pub type TwkSram3R = crate::FieldReader;
#[doc = "Field `twk_sram3` writer - < wakeup time of SRAM3 domain"]
pub type TwkSram3W<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `twksram1en` reader - < use software value when wake up SRAM1 or not"]
pub type Twksram1enR = crate::BitReader;
#[doc = "Field `twksram1en` writer - < use software value when wake up SRAM1 or not"]
pub type Twksram1enW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `twksram2en` reader - < use software value when wake up SRAM2 or not"]
pub type Twksram2enR = crate::BitReader;
#[doc = "Field `twksram2en` writer - < use software value when wake up SRAM2 or not"]
pub type Twksram2enW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `twksram3en` reader - < use software value when wake up SRAM3 or not"]
pub type Twksram3enR = crate::BitReader;
#[doc = "Field `twksram3en` writer - < use software value when wake up SRAM3 or not"]
pub type Twksram3enW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:7 - < wakeup time of SRAM1 domain"]
    #[inline(always)]
    pub fn twk_sram1(&self) -> TwkSram1R {
        TwkSram1R::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - < wakeup time of SRAM2 domain"]
    #[inline(always)]
    pub fn twk_sram2(&self) -> TwkSram2R {
        TwkSram2R::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:23 - < wakeup time of SRAM3 domain"]
    #[inline(always)]
    pub fn twk_sram3(&self) -> TwkSram3R {
        TwkSram3R::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bit 29 - < use software value when wake up SRAM1 or not"]
    #[inline(always)]
    pub fn twksram1en(&self) -> Twksram1enR {
        Twksram1enR::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - < use software value when wake up SRAM2 or not"]
    #[inline(always)]
    pub fn twksram2en(&self) -> Twksram2enR {
        Twksram2enR::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - < use software value when wake up SRAM3 or not"]
    #[inline(always)]
    pub fn twksram3en(&self) -> Twksram3enR {
        Twksram3enR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:7 - < wakeup time of SRAM1 domain"]
    #[inline(always)]
    pub fn twk_sram1(&mut self) -> TwkSram1W<'_, Par1Spec> {
        TwkSram1W::new(self, 0)
    }
    #[doc = "Bits 8:15 - < wakeup time of SRAM2 domain"]
    #[inline(always)]
    pub fn twk_sram2(&mut self) -> TwkSram2W<'_, Par1Spec> {
        TwkSram2W::new(self, 8)
    }
    #[doc = "Bits 16:23 - < wakeup time of SRAM3 domain"]
    #[inline(always)]
    pub fn twk_sram3(&mut self) -> TwkSram3W<'_, Par1Spec> {
        TwkSram3W::new(self, 16)
    }
    #[doc = "Bit 29 - < use software value when wake up SRAM1 or not"]
    #[inline(always)]
    pub fn twksram1en(&mut self) -> Twksram1enW<'_, Par1Spec> {
        Twksram1enW::new(self, 29)
    }
    #[doc = "Bit 30 - < use software value when wake up SRAM2 or not"]
    #[inline(always)]
    pub fn twksram2en(&mut self) -> Twksram2enW<'_, Par1Spec> {
        Twksram2enW::new(self, 30)
    }
    #[doc = "Bit 31 - < use software value when wake up SRAM3 or not"]
    #[inline(always)]
    pub fn twksram3en(&mut self) -> Twksram3enW<'_, Par1Spec> {
        Twksram3enW::new(self, 31)
    }
}
#[doc = "< PMU parameter register 1\n\nYou can [`read`](crate::Reg::read) this register and get [`par1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`par1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Par1Spec;
impl crate::RegisterSpec for Par1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`par1::R`](R) reader structure"]
impl crate::Readable for Par1Spec {}
#[doc = "`write(|w| ..)` method takes [`par1::W`](W) writer structure"]
impl crate::Writable for Par1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets par1 to value 0"]
impl crate::Resettable for Par1Spec {}
