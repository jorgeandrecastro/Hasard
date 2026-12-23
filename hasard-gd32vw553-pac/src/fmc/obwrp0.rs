#[doc = "Register `obwrp0` reader"]
pub type R = crate::R<Obwrp0Spec>;
#[doc = "Register `obwrp0` writer"]
pub type W = crate::W<Obwrp0Spec>;
#[doc = "Field `wrp0_spage` reader - < start page of write protection area 0"]
pub type Wrp0SpageR = crate::FieldReader<u16>;
#[doc = "Field `wrp0_spage` writer - < start page of write protection area 0"]
pub type Wrp0SpageW<'a, REG> = crate::FieldWriter<'a, REG, 10, u16>;
#[doc = "Field `wrp0_epage` reader - < end page of write protection area 0"]
pub type Wrp0EpageR = crate::FieldReader<u16>;
#[doc = "Field `wrp0_epage` writer - < end page of write protection area 0"]
pub type Wrp0EpageW<'a, REG> = crate::FieldWriter<'a, REG, 10, u16>;
impl R {
    #[doc = "Bits 0:9 - < start page of write protection area 0"]
    #[inline(always)]
    pub fn wrp0_spage(&self) -> Wrp0SpageR {
        Wrp0SpageR::new((self.bits & 0x03ff) as u16)
    }
    #[doc = "Bits 16:25 - < end page of write protection area 0"]
    #[inline(always)]
    pub fn wrp0_epage(&self) -> Wrp0EpageR {
        Wrp0EpageR::new(((self.bits >> 16) & 0x03ff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:9 - < start page of write protection area 0"]
    #[inline(always)]
    pub fn wrp0_spage(&mut self) -> Wrp0SpageW<'_, Obwrp0Spec> {
        Wrp0SpageW::new(self, 0)
    }
    #[doc = "Bits 16:25 - < end page of write protection area 0"]
    #[inline(always)]
    pub fn wrp0_epage(&mut self) -> Wrp0EpageW<'_, Obwrp0Spec> {
        Wrp0EpageW::new(self, 16)
    }
}
#[doc = "< FMC option byte write protection area register 0\n\nYou can [`read`](crate::Reg::read) this register and get [`obwrp0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`obwrp0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Obwrp0Spec;
impl crate::RegisterSpec for Obwrp0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`obwrp0::R`](R) reader structure"]
impl crate::Readable for Obwrp0Spec {}
#[doc = "`write(|w| ..)` method takes [`obwrp0::W`](W) writer structure"]
impl crate::Writable for Obwrp0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets obwrp0 to value 0"]
impl crate::Resettable for Obwrp0Spec {}
