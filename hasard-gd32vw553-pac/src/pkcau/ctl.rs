#[doc = "Register `ctl` reader"]
pub type R = crate::R<CtlSpec>;
#[doc = "Register `ctl` writer"]
pub type W = crate::W<CtlSpec>;
#[doc = "Field `pkcauen` reader - < PKCAU peripheral enable"]
pub type PkcauenR = crate::BitReader;
#[doc = "Field `pkcauen` writer - < PKCAU peripheral enable"]
pub type PkcauenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `start` reader - < start operation"]
pub type StartR = crate::BitReader;
#[doc = "Field `start` writer - < start operation"]
pub type StartW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `modesel` reader - < operation mode selection"]
pub type ModeselR = crate::FieldReader;
#[doc = "Field `modesel` writer - < operation mode selection"]
pub type ModeselW<'a, REG> = crate::FieldWriter<'a, REG, 6>;
#[doc = "Field `endie` reader - < end of operation interrupt enable"]
pub type EndieR = crate::BitReader;
#[doc = "Field `endie` writer - < end of operation interrupt enable"]
pub type EndieW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ramerrie` reader - < RAM error interrupt enable"]
pub type RamerrieR = crate::BitReader;
#[doc = "Field `ramerrie` writer - < RAM error interrupt enable"]
pub type RamerrieW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `addrerrie` reader - < address error interrupt enable"]
pub type AddrerrieR = crate::BitReader;
#[doc = "Field `addrerrie` writer - < address error interrupt enable"]
pub type AddrerrieW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - < PKCAU peripheral enable"]
    #[inline(always)]
    pub fn pkcauen(&self) -> PkcauenR {
        PkcauenR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - < start operation"]
    #[inline(always)]
    pub fn start(&self) -> StartR {
        StartR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 8:13 - < operation mode selection"]
    #[inline(always)]
    pub fn modesel(&self) -> ModeselR {
        ModeselR::new(((self.bits >> 8) & 0x3f) as u8)
    }
    #[doc = "Bit 17 - < end of operation interrupt enable"]
    #[inline(always)]
    pub fn endie(&self) -> EndieR {
        EndieR::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 19 - < RAM error interrupt enable"]
    #[inline(always)]
    pub fn ramerrie(&self) -> RamerrieR {
        RamerrieR::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - < address error interrupt enable"]
    #[inline(always)]
    pub fn addrerrie(&self) -> AddrerrieR {
        AddrerrieR::new(((self.bits >> 20) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - < PKCAU peripheral enable"]
    #[inline(always)]
    pub fn pkcauen(&mut self) -> PkcauenW<'_, CtlSpec> {
        PkcauenW::new(self, 0)
    }
    #[doc = "Bit 1 - < start operation"]
    #[inline(always)]
    pub fn start(&mut self) -> StartW<'_, CtlSpec> {
        StartW::new(self, 1)
    }
    #[doc = "Bits 8:13 - < operation mode selection"]
    #[inline(always)]
    pub fn modesel(&mut self) -> ModeselW<'_, CtlSpec> {
        ModeselW::new(self, 8)
    }
    #[doc = "Bit 17 - < end of operation interrupt enable"]
    #[inline(always)]
    pub fn endie(&mut self) -> EndieW<'_, CtlSpec> {
        EndieW::new(self, 17)
    }
    #[doc = "Bit 19 - < RAM error interrupt enable"]
    #[inline(always)]
    pub fn ramerrie(&mut self) -> RamerrieW<'_, CtlSpec> {
        RamerrieW::new(self, 19)
    }
    #[doc = "Bit 20 - < address error interrupt enable"]
    #[inline(always)]
    pub fn addrerrie(&mut self) -> AddrerrieW<'_, CtlSpec> {
        AddrerrieW::new(self, 20)
    }
}
#[doc = "< PKCAU control register\n\nYou can [`read`](crate::Reg::read) this register and get [`ctl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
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
