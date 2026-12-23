#[doc = "Register `cs0` reader"]
pub type R = crate::R<Cs0Spec>;
#[doc = "Register `cs0` writer"]
pub type W = crate::W<Cs0Spec>;
#[doc = "Field `wuf` reader - < wakeup flag"]
pub type WufR = crate::BitReader;
#[doc = "Field `wuf` writer - < wakeup flag"]
pub type WufW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `stbf` reader - < standby flag"]
pub type StbfR = crate::BitReader;
#[doc = "Field `stbf` writer - < standby flag"]
pub type StbfW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `lvdf` reader - < low voltage detector status flag"]
pub type LvdfR = crate::BitReader;
#[doc = "Field `lvdf` writer - < low voltage detector status flag"]
pub type LvdfW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `wupen0` reader - < wakeup pin0 enable"]
pub type Wupen0R = crate::BitReader;
#[doc = "Field `wupen0` writer - < wakeup pin0 enable"]
pub type Wupen0W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `wupen1` reader - < wakeup pin1 enable"]
pub type Wupen1R = crate::BitReader;
#[doc = "Field `wupen1` writer - < wakeup pin1 enable"]
pub type Wupen1W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `wupen2` reader - < wakeup pin2 enable"]
pub type Wupen2R = crate::BitReader;
#[doc = "Field `wupen2` writer - < wakeup pin2 enable"]
pub type Wupen2W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `wupen3` reader - < wakeup pin3 enable"]
pub type Wupen3R = crate::BitReader;
#[doc = "Field `wupen3` writer - < wakeup pin3 enable"]
pub type Wupen3W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ldovsrf` reader - < LDO voltage select ready flag"]
pub type LdovsrfR = crate::BitReader;
#[doc = "Field `ldovsrf` writer - < LDO voltage select ready flag"]
pub type LdovsrfW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ldrf` reader - < low-driver mode ready flag"]
pub type LdrfR = crate::FieldReader;
#[doc = "Field `ldrf` writer - < low-driver mode ready flag"]
pub type LdrfW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bit 0 - < wakeup flag"]
    #[inline(always)]
    pub fn wuf(&self) -> WufR {
        WufR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - < standby flag"]
    #[inline(always)]
    pub fn stbf(&self) -> StbfR {
        StbfR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - < low voltage detector status flag"]
    #[inline(always)]
    pub fn lvdf(&self) -> LvdfR {
        LvdfR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 8 - < wakeup pin0 enable"]
    #[inline(always)]
    pub fn wupen0(&self) -> Wupen0R {
        Wupen0R::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - < wakeup pin1 enable"]
    #[inline(always)]
    pub fn wupen1(&self) -> Wupen1R {
        Wupen1R::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - < wakeup pin2 enable"]
    #[inline(always)]
    pub fn wupen2(&self) -> Wupen2R {
        Wupen2R::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - < wakeup pin3 enable"]
    #[inline(always)]
    pub fn wupen3(&self) -> Wupen3R {
        Wupen3R::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 14 - < LDO voltage select ready flag"]
    #[inline(always)]
    pub fn ldovsrf(&self) -> LdovsrfR {
        LdovsrfR::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bits 18:19 - < low-driver mode ready flag"]
    #[inline(always)]
    pub fn ldrf(&self) -> LdrfR {
        LdrfR::new(((self.bits >> 18) & 3) as u8)
    }
}
impl W {
    #[doc = "Bit 0 - < wakeup flag"]
    #[inline(always)]
    pub fn wuf(&mut self) -> WufW<'_, Cs0Spec> {
        WufW::new(self, 0)
    }
    #[doc = "Bit 1 - < standby flag"]
    #[inline(always)]
    pub fn stbf(&mut self) -> StbfW<'_, Cs0Spec> {
        StbfW::new(self, 1)
    }
    #[doc = "Bit 2 - < low voltage detector status flag"]
    #[inline(always)]
    pub fn lvdf(&mut self) -> LvdfW<'_, Cs0Spec> {
        LvdfW::new(self, 2)
    }
    #[doc = "Bit 8 - < wakeup pin0 enable"]
    #[inline(always)]
    pub fn wupen0(&mut self) -> Wupen0W<'_, Cs0Spec> {
        Wupen0W::new(self, 8)
    }
    #[doc = "Bit 9 - < wakeup pin1 enable"]
    #[inline(always)]
    pub fn wupen1(&mut self) -> Wupen1W<'_, Cs0Spec> {
        Wupen1W::new(self, 9)
    }
    #[doc = "Bit 10 - < wakeup pin2 enable"]
    #[inline(always)]
    pub fn wupen2(&mut self) -> Wupen2W<'_, Cs0Spec> {
        Wupen2W::new(self, 10)
    }
    #[doc = "Bit 11 - < wakeup pin3 enable"]
    #[inline(always)]
    pub fn wupen3(&mut self) -> Wupen3W<'_, Cs0Spec> {
        Wupen3W::new(self, 11)
    }
    #[doc = "Bit 14 - < LDO voltage select ready flag"]
    #[inline(always)]
    pub fn ldovsrf(&mut self) -> LdovsrfW<'_, Cs0Spec> {
        LdovsrfW::new(self, 14)
    }
    #[doc = "Bits 18:19 - < low-driver mode ready flag"]
    #[inline(always)]
    pub fn ldrf(&mut self) -> LdrfW<'_, Cs0Spec> {
        LdrfW::new(self, 18)
    }
}
#[doc = "< PMU control and status register 0\n\nYou can [`read`](crate::Reg::read) this register and get [`cs0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cs0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Cs0Spec;
impl crate::RegisterSpec for Cs0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cs0::R`](R) reader structure"]
impl crate::Readable for Cs0Spec {}
#[doc = "`write(|w| ..)` method takes [`cs0::W`](W) writer structure"]
impl crate::Writable for Cs0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets cs0 to value 0"]
impl crate::Resettable for Cs0Spec {}
