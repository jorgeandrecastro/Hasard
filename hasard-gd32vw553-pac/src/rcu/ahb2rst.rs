#[doc = "Register `ahb2rst` reader"]
pub type R = crate::R<Ahb2rstSpec>;
#[doc = "Register `ahb2rst` writer"]
pub type W = crate::W<Ahb2rstSpec>;
#[doc = "Field `pkcaurst` reader - < PKCAU reset"]
pub type PkcaurstR = crate::BitReader;
#[doc = "Field `pkcaurst` writer - < PKCAU reset"]
pub type PkcaurstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `caurst` reader - < CAU reset"]
pub type CaurstR = crate::BitReader;
#[doc = "Field `caurst` writer - < CAU reset"]
pub type CaurstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `haurst` reader - < HAU reset"]
pub type HaurstR = crate::BitReader;
#[doc = "Field `haurst` writer - < HAU reset"]
pub type HaurstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `trngrst` reader - < TRNG reset"]
pub type TrngrstR = crate::BitReader;
#[doc = "Field `trngrst` writer - < TRNG reset"]
pub type TrngrstW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 3 - < PKCAU reset"]
    #[inline(always)]
    pub fn pkcaurst(&self) -> PkcaurstR {
        PkcaurstR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - < CAU reset"]
    #[inline(always)]
    pub fn caurst(&self) -> CaurstR {
        CaurstR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - < HAU reset"]
    #[inline(always)]
    pub fn haurst(&self) -> HaurstR {
        HaurstR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - < TRNG reset"]
    #[inline(always)]
    pub fn trngrst(&self) -> TrngrstR {
        TrngrstR::new(((self.bits >> 6) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 3 - < PKCAU reset"]
    #[inline(always)]
    pub fn pkcaurst(&mut self) -> PkcaurstW<'_, Ahb2rstSpec> {
        PkcaurstW::new(self, 3)
    }
    #[doc = "Bit 4 - < CAU reset"]
    #[inline(always)]
    pub fn caurst(&mut self) -> CaurstW<'_, Ahb2rstSpec> {
        CaurstW::new(self, 4)
    }
    #[doc = "Bit 5 - < HAU reset"]
    #[inline(always)]
    pub fn haurst(&mut self) -> HaurstW<'_, Ahb2rstSpec> {
        HaurstW::new(self, 5)
    }
    #[doc = "Bit 6 - < TRNG reset"]
    #[inline(always)]
    pub fn trngrst(&mut self) -> TrngrstW<'_, Ahb2rstSpec> {
        TrngrstW::new(self, 6)
    }
}
#[doc = "< AHB2 reset register\n\nYou can [`read`](crate::Reg::read) this register and get [`ahb2rst::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ahb2rst::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ahb2rstSpec;
impl crate::RegisterSpec for Ahb2rstSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ahb2rst::R`](R) reader structure"]
impl crate::Readable for Ahb2rstSpec {}
#[doc = "`write(|w| ..)` method takes [`ahb2rst::W`](W) writer structure"]
impl crate::Writable for Ahb2rstSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ahb2rst to value 0"]
impl crate::Resettable for Ahb2rstSpec {}
