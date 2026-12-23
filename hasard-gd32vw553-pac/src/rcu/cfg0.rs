#[doc = "Register `cfg0` reader"]
pub type R = crate::R<Cfg0Spec>;
#[doc = "Register `cfg0` writer"]
pub type W = crate::W<Cfg0Spec>;
#[doc = "Field `scs` reader - < system clock switch"]
pub type ScsR = crate::FieldReader;
#[doc = "Field `scs` writer - < system clock switch"]
pub type ScsW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `scss` reader - < system clock switch status"]
pub type ScssR = crate::FieldReader;
#[doc = "Field `scss` writer - < system clock switch status"]
pub type ScssW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `ahbpsc` reader - < AHB prescaler selection"]
pub type AhbpscR = crate::FieldReader;
#[doc = "Field `ahbpsc` writer - < AHB prescaler selection"]
pub type AhbpscW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `apb1psc` reader - < APB1 prescaler selection"]
pub type Apb1pscR = crate::FieldReader;
#[doc = "Field `apb1psc` writer - < APB1 prescaler selection"]
pub type Apb1pscW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `apb2psc` reader - < APB2 prescaler selection"]
pub type Apb2pscR = crate::FieldReader;
#[doc = "Field `apb2psc` writer - < APB2 prescaler selection"]
pub type Apb2pscW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `rtcdiv` reader - < RTC clock divider factor"]
pub type RtcdivR = crate::FieldReader;
#[doc = "Field `rtcdiv` writer - < RTC clock divider factor"]
pub type RtcdivW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Field `ckout0sel` reader - < CKOUT0 clock source selection"]
pub type Ckout0selR = crate::FieldReader;
#[doc = "Field `ckout0sel` writer - < CKOUT0 clock source selection"]
pub type Ckout0selW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `ckout0div` reader - < the CK_OUT0 divider which the CK_OUT0 frequency can be reduced"]
pub type Ckout0divR = crate::FieldReader;
#[doc = "Field `ckout0div` writer - < the CK_OUT0 divider which the CK_OUT0 frequency can be reduced"]
pub type Ckout0divW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `ckout1div` reader - < the CK_OUT1 divider which the CK_OUT1 frequency can be reduced"]
pub type Ckout1divR = crate::FieldReader;
#[doc = "Field `ckout1div` writer - < the CK_OUT1 divider which the CK_OUT1 frequency can be reduced"]
pub type Ckout1divW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `ckout1sel` reader - < CKOUT1 Clock Source Selection"]
pub type Ckout1selR = crate::FieldReader;
#[doc = "Field `ckout1sel` writer - < CKOUT1 Clock Source Selection"]
pub type Ckout1selW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bits 0:1 - < system clock switch"]
    #[inline(always)]
    pub fn scs(&self) -> ScsR {
        ScsR::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 2:3 - < system clock switch status"]
    #[inline(always)]
    pub fn scss(&self) -> ScssR {
        ScssR::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bits 4:7 - < AHB prescaler selection"]
    #[inline(always)]
    pub fn ahbpsc(&self) -> AhbpscR {
        AhbpscR::new(((self.bits >> 4) & 0x0f) as u8)
    }
    #[doc = "Bits 10:12 - < APB1 prescaler selection"]
    #[inline(always)]
    pub fn apb1psc(&self) -> Apb1pscR {
        Apb1pscR::new(((self.bits >> 10) & 7) as u8)
    }
    #[doc = "Bits 13:15 - < APB2 prescaler selection"]
    #[inline(always)]
    pub fn apb2psc(&self) -> Apb2pscR {
        Apb2pscR::new(((self.bits >> 13) & 7) as u8)
    }
    #[doc = "Bits 16:20 - < RTC clock divider factor"]
    #[inline(always)]
    pub fn rtcdiv(&self) -> RtcdivR {
        RtcdivR::new(((self.bits >> 16) & 0x1f) as u8)
    }
    #[doc = "Bits 21:23 - < CKOUT0 clock source selection"]
    #[inline(always)]
    pub fn ckout0sel(&self) -> Ckout0selR {
        Ckout0selR::new(((self.bits >> 21) & 7) as u8)
    }
    #[doc = "Bits 24:26 - < the CK_OUT0 divider which the CK_OUT0 frequency can be reduced"]
    #[inline(always)]
    pub fn ckout0div(&self) -> Ckout0divR {
        Ckout0divR::new(((self.bits >> 24) & 7) as u8)
    }
    #[doc = "Bits 27:29 - < the CK_OUT1 divider which the CK_OUT1 frequency can be reduced"]
    #[inline(always)]
    pub fn ckout1div(&self) -> Ckout1divR {
        Ckout1divR::new(((self.bits >> 27) & 7) as u8)
    }
    #[doc = "Bits 30:31 - < CKOUT1 Clock Source Selection"]
    #[inline(always)]
    pub fn ckout1sel(&self) -> Ckout1selR {
        Ckout1selR::new(((self.bits >> 30) & 3) as u8)
    }
}
impl W {
    #[doc = "Bits 0:1 - < system clock switch"]
    #[inline(always)]
    pub fn scs(&mut self) -> ScsW<'_, Cfg0Spec> {
        ScsW::new(self, 0)
    }
    #[doc = "Bits 2:3 - < system clock switch status"]
    #[inline(always)]
    pub fn scss(&mut self) -> ScssW<'_, Cfg0Spec> {
        ScssW::new(self, 2)
    }
    #[doc = "Bits 4:7 - < AHB prescaler selection"]
    #[inline(always)]
    pub fn ahbpsc(&mut self) -> AhbpscW<'_, Cfg0Spec> {
        AhbpscW::new(self, 4)
    }
    #[doc = "Bits 10:12 - < APB1 prescaler selection"]
    #[inline(always)]
    pub fn apb1psc(&mut self) -> Apb1pscW<'_, Cfg0Spec> {
        Apb1pscW::new(self, 10)
    }
    #[doc = "Bits 13:15 - < APB2 prescaler selection"]
    #[inline(always)]
    pub fn apb2psc(&mut self) -> Apb2pscW<'_, Cfg0Spec> {
        Apb2pscW::new(self, 13)
    }
    #[doc = "Bits 16:20 - < RTC clock divider factor"]
    #[inline(always)]
    pub fn rtcdiv(&mut self) -> RtcdivW<'_, Cfg0Spec> {
        RtcdivW::new(self, 16)
    }
    #[doc = "Bits 21:23 - < CKOUT0 clock source selection"]
    #[inline(always)]
    pub fn ckout0sel(&mut self) -> Ckout0selW<'_, Cfg0Spec> {
        Ckout0selW::new(self, 21)
    }
    #[doc = "Bits 24:26 - < the CK_OUT0 divider which the CK_OUT0 frequency can be reduced"]
    #[inline(always)]
    pub fn ckout0div(&mut self) -> Ckout0divW<'_, Cfg0Spec> {
        Ckout0divW::new(self, 24)
    }
    #[doc = "Bits 27:29 - < the CK_OUT1 divider which the CK_OUT1 frequency can be reduced"]
    #[inline(always)]
    pub fn ckout1div(&mut self) -> Ckout1divW<'_, Cfg0Spec> {
        Ckout1divW::new(self, 27)
    }
    #[doc = "Bits 30:31 - < CKOUT1 Clock Source Selection"]
    #[inline(always)]
    pub fn ckout1sel(&mut self) -> Ckout1selW<'_, Cfg0Spec> {
        Ckout1selW::new(self, 30)
    }
}
#[doc = "< clock configuration register 0\n\nYou can [`read`](crate::Reg::read) this register and get [`cfg0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cfg0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Cfg0Spec;
impl crate::RegisterSpec for Cfg0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cfg0::R`](R) reader structure"]
impl crate::Readable for Cfg0Spec {}
#[doc = "`write(|w| ..)` method takes [`cfg0::W`](W) writer structure"]
impl crate::Writable for Cfg0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets cfg0 to value 0"]
impl crate::Resettable for Cfg0Spec {}
