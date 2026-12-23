#[doc = "Register `nodec1` reader"]
pub type R = crate::R<Nodec1Spec>;
#[doc = "Register `nodec1` writer"]
pub type W = crate::W<Nodec1Spec>;
#[doc = "Field `nodec1_spage` reader - < start page of NO-RTDEC region 1"]
pub type Nodec1SpageR = crate::FieldReader<u16>;
#[doc = "Field `nodec1_spage` writer - < start page of NO-RTDEC region 1"]
pub type Nodec1SpageW<'a, REG> = crate::FieldWriter<'a, REG, 10, u16>;
#[doc = "Field `nodec1_epage` reader - < end page of NO-RTDEC region 1"]
pub type Nodec1EpageR = crate::FieldReader<u16>;
#[doc = "Field `nodec1_epage` writer - < end page of NO-RTDEC region 1"]
pub type Nodec1EpageW<'a, REG> = crate::FieldWriter<'a, REG, 10, u16>;
impl R {
    #[doc = "Bits 0:9 - < start page of NO-RTDEC region 1"]
    #[inline(always)]
    pub fn nodec1_spage(&self) -> Nodec1SpageR {
        Nodec1SpageR::new((self.bits & 0x03ff) as u16)
    }
    #[doc = "Bits 16:25 - < end page of NO-RTDEC region 1"]
    #[inline(always)]
    pub fn nodec1_epage(&self) -> Nodec1EpageR {
        Nodec1EpageR::new(((self.bits >> 16) & 0x03ff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:9 - < start page of NO-RTDEC region 1"]
    #[inline(always)]
    pub fn nodec1_spage(&mut self) -> Nodec1SpageW<'_, Nodec1Spec> {
        Nodec1SpageW::new(self, 0)
    }
    #[doc = "Bits 16:25 - < end page of NO-RTDEC region 1"]
    #[inline(always)]
    pub fn nodec1_epage(&mut self) -> Nodec1EpageW<'_, Nodec1Spec> {
        Nodec1EpageW::new(self, 16)
    }
}
#[doc = "< FMC NO-RTDEC region register 1\n\nYou can [`read`](crate::Reg::read) this register and get [`nodec1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`nodec1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Nodec1Spec;
impl crate::RegisterSpec for Nodec1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`nodec1::R`](R) reader structure"]
impl crate::Readable for Nodec1Spec {}
#[doc = "`write(|w| ..)` method takes [`nodec1::W`](W) writer structure"]
impl crate::Writable for Nodec1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets nodec1 to value 0"]
impl crate::Resettable for Nodec1Spec {}
