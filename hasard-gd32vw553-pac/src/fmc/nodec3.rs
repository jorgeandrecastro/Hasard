#[doc = "Register `nodec3` reader"]
pub type R = crate::R<Nodec3Spec>;
#[doc = "Register `nodec3` writer"]
pub type W = crate::W<Nodec3Spec>;
#[doc = "Field `nodec3_spage` reader - < start page of NO-RTDEC region 3"]
pub type Nodec3SpageR = crate::FieldReader<u16>;
#[doc = "Field `nodec3_spage` writer - < start page of NO-RTDEC region 3"]
pub type Nodec3SpageW<'a, REG> = crate::FieldWriter<'a, REG, 10, u16>;
#[doc = "Field `nodec3_epage` reader - < end page of NO-RTDEC region 3"]
pub type Nodec3EpageR = crate::FieldReader<u16>;
#[doc = "Field `nodec3_epage` writer - < end page of NO-RTDEC region 3"]
pub type Nodec3EpageW<'a, REG> = crate::FieldWriter<'a, REG, 10, u16>;
impl R {
    #[doc = "Bits 0:9 - < start page of NO-RTDEC region 3"]
    #[inline(always)]
    pub fn nodec3_spage(&self) -> Nodec3SpageR {
        Nodec3SpageR::new((self.bits & 0x03ff) as u16)
    }
    #[doc = "Bits 16:25 - < end page of NO-RTDEC region 3"]
    #[inline(always)]
    pub fn nodec3_epage(&self) -> Nodec3EpageR {
        Nodec3EpageR::new(((self.bits >> 16) & 0x03ff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:9 - < start page of NO-RTDEC region 3"]
    #[inline(always)]
    pub fn nodec3_spage(&mut self) -> Nodec3SpageW<'_, Nodec3Spec> {
        Nodec3SpageW::new(self, 0)
    }
    #[doc = "Bits 16:25 - < end page of NO-RTDEC region 3"]
    #[inline(always)]
    pub fn nodec3_epage(&mut self) -> Nodec3EpageW<'_, Nodec3Spec> {
        Nodec3EpageW::new(self, 16)
    }
}
#[doc = "< FMC NO-RTDEC region register 3\n\nYou can [`read`](crate::Reg::read) this register and get [`nodec3::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`nodec3::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Nodec3Spec;
impl crate::RegisterSpec for Nodec3Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`nodec3::R`](R) reader structure"]
impl crate::Readable for Nodec3Spec {}
#[doc = "`write(|w| ..)` method takes [`nodec3::W`](W) writer structure"]
impl crate::Writable for Nodec3Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets nodec3 to value 0"]
impl crate::Resettable for Nodec3Spec {}
