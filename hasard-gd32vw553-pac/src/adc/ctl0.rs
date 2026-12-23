#[doc = "Register `ctl0` reader"]
pub type R = crate::R<Ctl0Spec>;
#[doc = "Register `ctl0` writer"]
pub type W = crate::W<Ctl0Spec>;
#[doc = "Field `wdchsel` reader - < analog watchdog channel select bits"]
pub type WdchselR = crate::FieldReader;
#[doc = "Field `wdchsel` writer - < analog watchdog channel select bits"]
pub type WdchselW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Field `eocie` reader - < interrupt enable for EOC"]
pub type EocieR = crate::BitReader;
#[doc = "Field `eocie` writer - < interrupt enable for EOC"]
pub type EocieW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `wdeie` reader - < analog watchdog interrupt enable"]
pub type WdeieR = crate::BitReader;
#[doc = "Field `wdeie` writer - < analog watchdog interrupt enable"]
pub type WdeieW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `eoicie` reader - < interrupt enable for inserted channels"]
pub type EoicieR = crate::BitReader;
#[doc = "Field `eoicie` writer - < interrupt enable for inserted channels"]
pub type EoicieW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `sm` reader - < scan mode"]
pub type SmR = crate::BitReader;
#[doc = "Field `sm` writer - < scan mode"]
pub type SmW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `wdsc` reader - < when in scan mode, analog watchdog is effective on a single channel"]
pub type WdscR = crate::BitReader;
#[doc = "Field `wdsc` writer - < when in scan mode, analog watchdog is effective on a single channel"]
pub type WdscW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ica` reader - < automatic inserted group conversion"]
pub type IcaR = crate::BitReader;
#[doc = "Field `ica` writer - < automatic inserted group conversion"]
pub type IcaW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `disrc` reader - < discontinuous mode on routine channels"]
pub type DisrcR = crate::BitReader;
#[doc = "Field `disrc` writer - < discontinuous mode on routine channels"]
pub type DisrcW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `disic` reader - < discontinuous mode on inserted channels"]
pub type DisicR = crate::BitReader;
#[doc = "Field `disic` writer - < discontinuous mode on inserted channels"]
pub type DisicW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `disnum` reader - < discontinuous mode channel count"]
pub type DisnumR = crate::FieldReader;
#[doc = "Field `disnum` writer - < discontinuous mode channel count"]
pub type DisnumW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `iwden` reader - < analog watchdog enable on inserted channels"]
pub type IwdenR = crate::BitReader;
#[doc = "Field `iwden` writer - < analog watchdog enable on inserted channels"]
pub type IwdenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `rwden` reader - < analog watchdog enable on routine channels"]
pub type RwdenR = crate::BitReader;
#[doc = "Field `rwden` writer - < analog watchdog enable on routine channels"]
pub type RwdenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `dres` reader - < data resolution"]
pub type DresR = crate::FieldReader;
#[doc = "Field `dres` writer - < data resolution"]
pub type DresW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `rovfie` reader - < interrupt enable for ROVF"]
pub type RovfieR = crate::BitReader;
#[doc = "Field `rovfie` writer - < interrupt enable for ROVF"]
pub type RovfieW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:4 - < analog watchdog channel select bits"]
    #[inline(always)]
    pub fn wdchsel(&self) -> WdchselR {
        WdchselR::new((self.bits & 0x1f) as u8)
    }
    #[doc = "Bit 5 - < interrupt enable for EOC"]
    #[inline(always)]
    pub fn eocie(&self) -> EocieR {
        EocieR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - < analog watchdog interrupt enable"]
    #[inline(always)]
    pub fn wdeie(&self) -> WdeieR {
        WdeieR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - < interrupt enable for inserted channels"]
    #[inline(always)]
    pub fn eoicie(&self) -> EoicieR {
        EoicieR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - < scan mode"]
    #[inline(always)]
    pub fn sm(&self) -> SmR {
        SmR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - < when in scan mode, analog watchdog is effective on a single channel"]
    #[inline(always)]
    pub fn wdsc(&self) -> WdscR {
        WdscR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - < automatic inserted group conversion"]
    #[inline(always)]
    pub fn ica(&self) -> IcaR {
        IcaR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - < discontinuous mode on routine channels"]
    #[inline(always)]
    pub fn disrc(&self) -> DisrcR {
        DisrcR::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - < discontinuous mode on inserted channels"]
    #[inline(always)]
    pub fn disic(&self) -> DisicR {
        DisicR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bits 13:15 - < discontinuous mode channel count"]
    #[inline(always)]
    pub fn disnum(&self) -> DisnumR {
        DisnumR::new(((self.bits >> 13) & 7) as u8)
    }
    #[doc = "Bit 22 - < analog watchdog enable on inserted channels"]
    #[inline(always)]
    pub fn iwden(&self) -> IwdenR {
        IwdenR::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - < analog watchdog enable on routine channels"]
    #[inline(always)]
    pub fn rwden(&self) -> RwdenR {
        RwdenR::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bits 24:25 - < data resolution"]
    #[inline(always)]
    pub fn dres(&self) -> DresR {
        DresR::new(((self.bits >> 24) & 3) as u8)
    }
    #[doc = "Bit 26 - < interrupt enable for ROVF"]
    #[inline(always)]
    pub fn rovfie(&self) -> RovfieR {
        RovfieR::new(((self.bits >> 26) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:4 - < analog watchdog channel select bits"]
    #[inline(always)]
    pub fn wdchsel(&mut self) -> WdchselW<'_, Ctl0Spec> {
        WdchselW::new(self, 0)
    }
    #[doc = "Bit 5 - < interrupt enable for EOC"]
    #[inline(always)]
    pub fn eocie(&mut self) -> EocieW<'_, Ctl0Spec> {
        EocieW::new(self, 5)
    }
    #[doc = "Bit 6 - < analog watchdog interrupt enable"]
    #[inline(always)]
    pub fn wdeie(&mut self) -> WdeieW<'_, Ctl0Spec> {
        WdeieW::new(self, 6)
    }
    #[doc = "Bit 7 - < interrupt enable for inserted channels"]
    #[inline(always)]
    pub fn eoicie(&mut self) -> EoicieW<'_, Ctl0Spec> {
        EoicieW::new(self, 7)
    }
    #[doc = "Bit 8 - < scan mode"]
    #[inline(always)]
    pub fn sm(&mut self) -> SmW<'_, Ctl0Spec> {
        SmW::new(self, 8)
    }
    #[doc = "Bit 9 - < when in scan mode, analog watchdog is effective on a single channel"]
    #[inline(always)]
    pub fn wdsc(&mut self) -> WdscW<'_, Ctl0Spec> {
        WdscW::new(self, 9)
    }
    #[doc = "Bit 10 - < automatic inserted group conversion"]
    #[inline(always)]
    pub fn ica(&mut self) -> IcaW<'_, Ctl0Spec> {
        IcaW::new(self, 10)
    }
    #[doc = "Bit 11 - < discontinuous mode on routine channels"]
    #[inline(always)]
    pub fn disrc(&mut self) -> DisrcW<'_, Ctl0Spec> {
        DisrcW::new(self, 11)
    }
    #[doc = "Bit 12 - < discontinuous mode on inserted channels"]
    #[inline(always)]
    pub fn disic(&mut self) -> DisicW<'_, Ctl0Spec> {
        DisicW::new(self, 12)
    }
    #[doc = "Bits 13:15 - < discontinuous mode channel count"]
    #[inline(always)]
    pub fn disnum(&mut self) -> DisnumW<'_, Ctl0Spec> {
        DisnumW::new(self, 13)
    }
    #[doc = "Bit 22 - < analog watchdog enable on inserted channels"]
    #[inline(always)]
    pub fn iwden(&mut self) -> IwdenW<'_, Ctl0Spec> {
        IwdenW::new(self, 22)
    }
    #[doc = "Bit 23 - < analog watchdog enable on routine channels"]
    #[inline(always)]
    pub fn rwden(&mut self) -> RwdenW<'_, Ctl0Spec> {
        RwdenW::new(self, 23)
    }
    #[doc = "Bits 24:25 - < data resolution"]
    #[inline(always)]
    pub fn dres(&mut self) -> DresW<'_, Ctl0Spec> {
        DresW::new(self, 24)
    }
    #[doc = "Bit 26 - < interrupt enable for ROVF"]
    #[inline(always)]
    pub fn rovfie(&mut self) -> RovfieW<'_, Ctl0Spec> {
        RovfieW::new(self, 26)
    }
}
#[doc = "< ADC control register 0\n\nYou can [`read`](crate::Reg::read) this register and get [`ctl0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctl0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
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
