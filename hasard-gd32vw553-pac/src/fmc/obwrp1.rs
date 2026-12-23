#[doc = "Register `obwrp1` reader"]
pub type R = crate::R<Obwrp1Spec>;
#[doc = "Register `obwrp1` writer"]
pub type W = crate::W<Obwrp1Spec>;
#[doc = "Field `wrp1_spage` reader - < start page of write protection area 1"]
pub type Wrp1SpageR = crate::FieldReader<u16>;
#[doc = "Field `wrp1_spage` writer - < start page of write protection area 1"]
pub type Wrp1SpageW<'a, REG> = crate::FieldWriter<'a, REG, 10, u16>;
#[doc = "Field `wrp1_epage` reader - < end page of write protection area 1"]
pub type Wrp1EpageR = crate::FieldReader<u16>;
#[doc = "Field `wrp1_epage` writer - < end page of write protection area 1"]
pub type Wrp1EpageW<'a, REG> = crate::FieldWriter<'a, REG, 10, u16>;
impl R {
    #[doc = "Bits 0:9 - < start page of write protection area 1"]
    #[inline(always)]
    pub fn wrp1_spage(&self) -> Wrp1SpageR {
        Wrp1SpageR::new((self.bits & 0x03ff) as u16)
    }
    #[doc = "Bits 16:25 - < end page of write protection area 1"]
    #[inline(always)]
    pub fn wrp1_epage(&self) -> Wrp1EpageR {
        Wrp1EpageR::new(((self.bits >> 16) & 0x03ff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:9 - < start page of write protection area 1"]
    #[inline(always)]
    pub fn wrp1_spage(&mut self) -> Wrp1SpageW<'_, Obwrp1Spec> {
        Wrp1SpageW::new(self, 0)
    }
    #[doc = "Bits 16:25 - < end page of write protection area 1"]
    #[inline(always)]
    pub fn wrp1_epage(&mut self) -> Wrp1EpageW<'_, Obwrp1Spec> {
        Wrp1EpageW::new(self, 16)
    }
}
#[doc = "< FMC option byte write protection area register 1\n\nYou can [`read`](crate::Reg::read) this register and get [`obwrp1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`obwrp1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Obwrp1Spec;
impl crate::RegisterSpec for Obwrp1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`obwrp1::R`](R) reader structure"]
impl crate::Readable for Obwrp1Spec {}
#[doc = "`write(|w| ..)` method takes [`obwrp1::W`](W) writer structure"]
impl crate::Writable for Obwrp1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets obwrp1 to value 0"]
impl crate::Resettable for Obwrp1Spec {}
