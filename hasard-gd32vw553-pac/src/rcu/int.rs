#[doc = "Register `int` reader"]
pub type R = crate::R<IntSpec>;
#[doc = "Register `int` writer"]
pub type W = crate::W<IntSpec>;
#[doc = "Field `irc32kstbif` reader - < IRC32K stabilization interrupt flag"]
pub type Irc32kstbifR = crate::BitReader;
#[doc = "Field `irc32kstbif` writer - < IRC32K stabilization interrupt flag"]
pub type Irc32kstbifW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `lxtalstbif` reader - < LXTAL stabilization interrupt flag"]
pub type LxtalstbifR = crate::BitReader;
#[doc = "Field `lxtalstbif` writer - < LXTAL stabilization interrupt flag"]
pub type LxtalstbifW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `irc16mstbif` reader - < IRC16M stabilization interrupt flag"]
pub type Irc16mstbifR = crate::BitReader;
#[doc = "Field `irc16mstbif` writer - < IRC16M stabilization interrupt flag"]
pub type Irc16mstbifW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `hxtalstbif` reader - < HXTAL stabilization interrupt flag"]
pub type HxtalstbifR = crate::BitReader;
#[doc = "Field `hxtalstbif` writer - < HXTAL stabilization interrupt flag"]
pub type HxtalstbifW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `plldigstbif` reader - < PLLDIG stabilization interrupt flag"]
pub type PlldigstbifR = crate::BitReader;
#[doc = "Field `plldigstbif` writer - < PLLDIG stabilization interrupt flag"]
pub type PlldigstbifW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ckmif` reader - < HXTAL clock stuck interrupt flag"]
pub type CkmifR = crate::BitReader;
#[doc = "Field `ckmif` writer - < HXTAL clock stuck interrupt flag"]
pub type CkmifW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `irc32kstbie` reader - < IRC32K stabilization interrupt enable"]
pub type Irc32kstbieR = crate::BitReader;
#[doc = "Field `irc32kstbie` writer - < IRC32K stabilization interrupt enable"]
pub type Irc32kstbieW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `lxtalstbie` reader - < LXTAL stabilization interrupt enable"]
pub type LxtalstbieR = crate::BitReader;
#[doc = "Field `lxtalstbie` writer - < LXTAL stabilization interrupt enable"]
pub type LxtalstbieW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `irc16mstbie` reader - < IRC16M stabilization interrupt enable"]
pub type Irc16mstbieR = crate::BitReader;
#[doc = "Field `irc16mstbie` writer - < IRC16M stabilization interrupt enable"]
pub type Irc16mstbieW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `hxtalstbie` reader - < HXTAL stabilization interrupt enable"]
pub type HxtalstbieR = crate::BitReader;
#[doc = "Field `hxtalstbie` writer - < HXTAL stabilization interrupt enable"]
pub type HxtalstbieW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `plldigstbie` reader - < PLLDIG stabilization interrupt enable"]
pub type PlldigstbieR = crate::BitReader;
#[doc = "Field `plldigstbie` writer - < PLLDIG stabilization interrupt enable"]
pub type PlldigstbieW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `irc32kstbic` reader - < IRC32K stabilization interrupt clear"]
pub type Irc32kstbicR = crate::BitReader;
#[doc = "Field `irc32kstbic` writer - < IRC32K stabilization interrupt clear"]
pub type Irc32kstbicW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `lxtalstbic` reader - < LXTAL stabilization interrupt clear"]
pub type LxtalstbicR = crate::BitReader;
#[doc = "Field `lxtalstbic` writer - < LXTAL stabilization interrupt clear"]
pub type LxtalstbicW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `irc16mstbic` reader - < IRC16M stabilization interrupt clear"]
pub type Irc16mstbicR = crate::BitReader;
#[doc = "Field `irc16mstbic` writer - < IRC16M stabilization interrupt clear"]
pub type Irc16mstbicW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `hxtalstbic` reader - < HXTAL stabilization interrupt clear"]
pub type HxtalstbicR = crate::BitReader;
#[doc = "Field `hxtalstbic` writer - < HXTAL stabilization interrupt clear"]
pub type HxtalstbicW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `plldigstbic` reader - < PLLDIG stabilization interrupt clear"]
pub type PlldigstbicR = crate::BitReader;
#[doc = "Field `plldigstbic` writer - < PLLDIG stabilization interrupt clear"]
pub type PlldigstbicW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ckmic` reader - < HXTAL clock stuck interrupt clear"]
pub type CkmicR = crate::BitReader;
#[doc = "Field `ckmic` writer - < HXTAL clock stuck interrupt clear"]
pub type CkmicW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - < IRC32K stabilization interrupt flag"]
    #[inline(always)]
    pub fn irc32kstbif(&self) -> Irc32kstbifR {
        Irc32kstbifR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - < LXTAL stabilization interrupt flag"]
    #[inline(always)]
    pub fn lxtalstbif(&self) -> LxtalstbifR {
        LxtalstbifR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - < IRC16M stabilization interrupt flag"]
    #[inline(always)]
    pub fn irc16mstbif(&self) -> Irc16mstbifR {
        Irc16mstbifR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - < HXTAL stabilization interrupt flag"]
    #[inline(always)]
    pub fn hxtalstbif(&self) -> HxtalstbifR {
        HxtalstbifR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 6 - < PLLDIG stabilization interrupt flag"]
    #[inline(always)]
    pub fn plldigstbif(&self) -> PlldigstbifR {
        PlldigstbifR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - < HXTAL clock stuck interrupt flag"]
    #[inline(always)]
    pub fn ckmif(&self) -> CkmifR {
        CkmifR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - < IRC32K stabilization interrupt enable"]
    #[inline(always)]
    pub fn irc32kstbie(&self) -> Irc32kstbieR {
        Irc32kstbieR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - < LXTAL stabilization interrupt enable"]
    #[inline(always)]
    pub fn lxtalstbie(&self) -> LxtalstbieR {
        LxtalstbieR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - < IRC16M stabilization interrupt enable"]
    #[inline(always)]
    pub fn irc16mstbie(&self) -> Irc16mstbieR {
        Irc16mstbieR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - < HXTAL stabilization interrupt enable"]
    #[inline(always)]
    pub fn hxtalstbie(&self) -> HxtalstbieR {
        HxtalstbieR::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 14 - < PLLDIG stabilization interrupt enable"]
    #[inline(always)]
    pub fn plldigstbie(&self) -> PlldigstbieR {
        PlldigstbieR::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 16 - < IRC32K stabilization interrupt clear"]
    #[inline(always)]
    pub fn irc32kstbic(&self) -> Irc32kstbicR {
        Irc32kstbicR::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - < LXTAL stabilization interrupt clear"]
    #[inline(always)]
    pub fn lxtalstbic(&self) -> LxtalstbicR {
        LxtalstbicR::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - < IRC16M stabilization interrupt clear"]
    #[inline(always)]
    pub fn irc16mstbic(&self) -> Irc16mstbicR {
        Irc16mstbicR::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - < HXTAL stabilization interrupt clear"]
    #[inline(always)]
    pub fn hxtalstbic(&self) -> HxtalstbicR {
        HxtalstbicR::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 22 - < PLLDIG stabilization interrupt clear"]
    #[inline(always)]
    pub fn plldigstbic(&self) -> PlldigstbicR {
        PlldigstbicR::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - < HXTAL clock stuck interrupt clear"]
    #[inline(always)]
    pub fn ckmic(&self) -> CkmicR {
        CkmicR::new(((self.bits >> 23) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - < IRC32K stabilization interrupt flag"]
    #[inline(always)]
    pub fn irc32kstbif(&mut self) -> Irc32kstbifW<'_, IntSpec> {
        Irc32kstbifW::new(self, 0)
    }
    #[doc = "Bit 1 - < LXTAL stabilization interrupt flag"]
    #[inline(always)]
    pub fn lxtalstbif(&mut self) -> LxtalstbifW<'_, IntSpec> {
        LxtalstbifW::new(self, 1)
    }
    #[doc = "Bit 2 - < IRC16M stabilization interrupt flag"]
    #[inline(always)]
    pub fn irc16mstbif(&mut self) -> Irc16mstbifW<'_, IntSpec> {
        Irc16mstbifW::new(self, 2)
    }
    #[doc = "Bit 3 - < HXTAL stabilization interrupt flag"]
    #[inline(always)]
    pub fn hxtalstbif(&mut self) -> HxtalstbifW<'_, IntSpec> {
        HxtalstbifW::new(self, 3)
    }
    #[doc = "Bit 6 - < PLLDIG stabilization interrupt flag"]
    #[inline(always)]
    pub fn plldigstbif(&mut self) -> PlldigstbifW<'_, IntSpec> {
        PlldigstbifW::new(self, 6)
    }
    #[doc = "Bit 7 - < HXTAL clock stuck interrupt flag"]
    #[inline(always)]
    pub fn ckmif(&mut self) -> CkmifW<'_, IntSpec> {
        CkmifW::new(self, 7)
    }
    #[doc = "Bit 8 - < IRC32K stabilization interrupt enable"]
    #[inline(always)]
    pub fn irc32kstbie(&mut self) -> Irc32kstbieW<'_, IntSpec> {
        Irc32kstbieW::new(self, 8)
    }
    #[doc = "Bit 9 - < LXTAL stabilization interrupt enable"]
    #[inline(always)]
    pub fn lxtalstbie(&mut self) -> LxtalstbieW<'_, IntSpec> {
        LxtalstbieW::new(self, 9)
    }
    #[doc = "Bit 10 - < IRC16M stabilization interrupt enable"]
    #[inline(always)]
    pub fn irc16mstbie(&mut self) -> Irc16mstbieW<'_, IntSpec> {
        Irc16mstbieW::new(self, 10)
    }
    #[doc = "Bit 11 - < HXTAL stabilization interrupt enable"]
    #[inline(always)]
    pub fn hxtalstbie(&mut self) -> HxtalstbieW<'_, IntSpec> {
        HxtalstbieW::new(self, 11)
    }
    #[doc = "Bit 14 - < PLLDIG stabilization interrupt enable"]
    #[inline(always)]
    pub fn plldigstbie(&mut self) -> PlldigstbieW<'_, IntSpec> {
        PlldigstbieW::new(self, 14)
    }
    #[doc = "Bit 16 - < IRC32K stabilization interrupt clear"]
    #[inline(always)]
    pub fn irc32kstbic(&mut self) -> Irc32kstbicW<'_, IntSpec> {
        Irc32kstbicW::new(self, 16)
    }
    #[doc = "Bit 17 - < LXTAL stabilization interrupt clear"]
    #[inline(always)]
    pub fn lxtalstbic(&mut self) -> LxtalstbicW<'_, IntSpec> {
        LxtalstbicW::new(self, 17)
    }
    #[doc = "Bit 18 - < IRC16M stabilization interrupt clear"]
    #[inline(always)]
    pub fn irc16mstbic(&mut self) -> Irc16mstbicW<'_, IntSpec> {
        Irc16mstbicW::new(self, 18)
    }
    #[doc = "Bit 19 - < HXTAL stabilization interrupt clear"]
    #[inline(always)]
    pub fn hxtalstbic(&mut self) -> HxtalstbicW<'_, IntSpec> {
        HxtalstbicW::new(self, 19)
    }
    #[doc = "Bit 22 - < PLLDIG stabilization interrupt clear"]
    #[inline(always)]
    pub fn plldigstbic(&mut self) -> PlldigstbicW<'_, IntSpec> {
        PlldigstbicW::new(self, 22)
    }
    #[doc = "Bit 23 - < HXTAL clock stuck interrupt clear"]
    #[inline(always)]
    pub fn ckmic(&mut self) -> CkmicW<'_, IntSpec> {
        CkmicW::new(self, 23)
    }
}
#[doc = "< clock interrupt register\n\nYou can [`read`](crate::Reg::read) this register and get [`int::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`int::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IntSpec;
impl crate::RegisterSpec for IntSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`int::R`](R) reader structure"]
impl crate::Readable for IntSpec {}
#[doc = "`write(|w| ..)` method takes [`int::W`](W) writer structure"]
impl crate::Writable for IntSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets int to value 0"]
impl crate::Resettable for IntSpec {}
