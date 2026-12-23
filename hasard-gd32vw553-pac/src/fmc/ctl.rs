#[doc = "Register `ctl` reader"]
pub type R = crate::R<CtlSpec>;
#[doc = "Register `ctl` writer"]
pub type W = crate::W<CtlSpec>;
#[doc = "Field `pg` reader - < main flash program command"]
pub type PgR = crate::BitReader;
#[doc = "Field `pg` writer - < main flash program command"]
pub type PgW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `per` reader - < main flash page erase command"]
pub type PerR = crate::BitReader;
#[doc = "Field `per` writer - < main flash page erase command"]
pub type PerW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `mer` reader - < main flash mass erase command"]
pub type MerR = crate::BitReader;
#[doc = "Field `mer` writer - < main flash mass erase command"]
pub type MerW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `wtpg` reader - < WiFi trim program command"]
pub type WtpgR = crate::BitReader;
#[doc = "Field `wtpg` writer - < WiFi trim program command"]
pub type WtpgW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `start` reader - < send erase command to FMC"]
pub type StartR = crate::BitReader;
#[doc = "Field `start` writer - < send erase command to FMC"]
pub type StartW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `lk` reader - < FMC_CTL lock"]
pub type LkR = crate::BitReader;
#[doc = "Field `lk` writer - < FMC_CTL lock"]
pub type LkW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `obwen` reader - < FMC_OBR / FMC_OBUSER / FMC_OBWRPx (x=0,1) / FMC_NODECx (x=0,1,2,3) / FMC_OFRG / FMC_OFVR write enable"]
pub type ObwenR = crate::BitReader;
#[doc = "Field `obwen` writer - < FMC_OBR / FMC_OBUSER / FMC_OBWRPx (x=0,1) / FMC_NODECx (x=0,1,2,3) / FMC_OFRG / FMC_OFVR write enable"]
pub type ObwenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `errie` reader - < error interrupt enable"]
pub type ErrieR = crate::BitReader;
#[doc = "Field `errie` writer - < error interrupt enable"]
pub type ErrieW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `endie` reader - < end of operation interrupt enable"]
pub type EndieR = crate::BitReader;
#[doc = "Field `endie` writer - < end of operation interrupt enable"]
pub type EndieW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `obstart` reader - < option bytes modification start"]
pub type ObstartR = crate::BitReader;
#[doc = "Field `obstart` writer - < option bytes modification start"]
pub type ObstartW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `obrld` reader - < option bytes reload"]
pub type ObrldR = crate::BitReader;
#[doc = "Field `obrld` writer - < option bytes reload"]
pub type ObrldW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - < main flash program command"]
    #[inline(always)]
    pub fn pg(&self) -> PgR {
        PgR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - < main flash page erase command"]
    #[inline(always)]
    pub fn per(&self) -> PerR {
        PerR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - < main flash mass erase command"]
    #[inline(always)]
    pub fn mer(&self) -> MerR {
        MerR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - < WiFi trim program command"]
    #[inline(always)]
    pub fn wtpg(&self) -> WtpgR {
        WtpgR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 6 - < send erase command to FMC"]
    #[inline(always)]
    pub fn start(&self) -> StartR {
        StartR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - < FMC_CTL lock"]
    #[inline(always)]
    pub fn lk(&self) -> LkR {
        LkR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 9 - < FMC_OBR / FMC_OBUSER / FMC_OBWRPx (x=0,1) / FMC_NODECx (x=0,1,2,3) / FMC_OFRG / FMC_OFVR write enable"]
    #[inline(always)]
    pub fn obwen(&self) -> ObwenR {
        ObwenR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - < error interrupt enable"]
    #[inline(always)]
    pub fn errie(&self) -> ErrieR {
        ErrieR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 12 - < end of operation interrupt enable"]
    #[inline(always)]
    pub fn endie(&self) -> EndieR {
        EndieR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 14 - < option bytes modification start"]
    #[inline(always)]
    pub fn obstart(&self) -> ObstartR {
        ObstartR::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - < option bytes reload"]
    #[inline(always)]
    pub fn obrld(&self) -> ObrldR {
        ObrldR::new(((self.bits >> 15) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - < main flash program command"]
    #[inline(always)]
    pub fn pg(&mut self) -> PgW<'_, CtlSpec> {
        PgW::new(self, 0)
    }
    #[doc = "Bit 1 - < main flash page erase command"]
    #[inline(always)]
    pub fn per(&mut self) -> PerW<'_, CtlSpec> {
        PerW::new(self, 1)
    }
    #[doc = "Bit 2 - < main flash mass erase command"]
    #[inline(always)]
    pub fn mer(&mut self) -> MerW<'_, CtlSpec> {
        MerW::new(self, 2)
    }
    #[doc = "Bit 3 - < WiFi trim program command"]
    #[inline(always)]
    pub fn wtpg(&mut self) -> WtpgW<'_, CtlSpec> {
        WtpgW::new(self, 3)
    }
    #[doc = "Bit 6 - < send erase command to FMC"]
    #[inline(always)]
    pub fn start(&mut self) -> StartW<'_, CtlSpec> {
        StartW::new(self, 6)
    }
    #[doc = "Bit 7 - < FMC_CTL lock"]
    #[inline(always)]
    pub fn lk(&mut self) -> LkW<'_, CtlSpec> {
        LkW::new(self, 7)
    }
    #[doc = "Bit 9 - < FMC_OBR / FMC_OBUSER / FMC_OBWRPx (x=0,1) / FMC_NODECx (x=0,1,2,3) / FMC_OFRG / FMC_OFVR write enable"]
    #[inline(always)]
    pub fn obwen(&mut self) -> ObwenW<'_, CtlSpec> {
        ObwenW::new(self, 9)
    }
    #[doc = "Bit 10 - < error interrupt enable"]
    #[inline(always)]
    pub fn errie(&mut self) -> ErrieW<'_, CtlSpec> {
        ErrieW::new(self, 10)
    }
    #[doc = "Bit 12 - < end of operation interrupt enable"]
    #[inline(always)]
    pub fn endie(&mut self) -> EndieW<'_, CtlSpec> {
        EndieW::new(self, 12)
    }
    #[doc = "Bit 14 - < option bytes modification start"]
    #[inline(always)]
    pub fn obstart(&mut self) -> ObstartW<'_, CtlSpec> {
        ObstartW::new(self, 14)
    }
    #[doc = "Bit 15 - < option bytes reload"]
    #[inline(always)]
    pub fn obrld(&mut self) -> ObrldW<'_, CtlSpec> {
        ObrldW::new(self, 15)
    }
}
#[doc = "< FMC control register\n\nYou can [`read`](crate::Reg::read) this register and get [`ctl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CtlSpec;
impl crate::RegisterSpec for CtlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ctl::R`](R) reader structure"]
impl crate::Readable for CtlSpec {}
#[doc = "`write(|w| ..)` method takes [`ctl::W`](W) writer structure"]
impl crate::Writable for CtlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ctl to value 0"]
impl crate::Resettable for CtlSpec {}
