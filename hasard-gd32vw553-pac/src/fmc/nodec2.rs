#[doc = "Register `nodec2` reader"]
pub type R = crate::R<Nodec2Spec>;
#[doc = "Register `nodec2` writer"]
pub type W = crate::W<Nodec2Spec>;
#[doc = "Field `nodec2_spage` reader - < start page of NO-RTDEC region 2"]
pub type Nodec2SpageR = crate::FieldReader<u16>;
#[doc = "Field `nodec2_spage` writer - < start page of NO-RTDEC region 2"]
pub type Nodec2SpageW<'a, REG> = crate::FieldWriter<'a, REG, 10, u16>;
#[doc = "Field `nodec2_epage` reader - < end page of NO-RTDEC region 2"]
pub type Nodec2EpageR = crate::FieldReader<u16>;
#[doc = "Field `nodec2_epage` writer - < end page of NO-RTDEC region 2"]
pub type Nodec2EpageW<'a, REG> = crate::FieldWriter<'a, REG, 10, u16>;
impl R {
    #[doc = "Bits 0:9 - < start page of NO-RTDEC region 2"]
    #[inline(always)]
    pub fn nodec2_spage(&self) -> Nodec2SpageR {
        Nodec2SpageR::new((self.bits & 0x03ff) as u16)
    }
    #[doc = "Bits 16:25 - < end page of NO-RTDEC region 2"]
    #[inline(always)]
    pub fn nodec2_epage(&self) -> Nodec2EpageR {
        Nodec2EpageR::new(((self.bits >> 16) & 0x03ff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:9 - < start page of NO-RTDEC region 2"]
    #[inline(always)]
    pub fn nodec2_spage(&mut self) -> Nodec2SpageW<'_, Nodec2Spec> {
        Nodec2SpageW::new(self, 0)
    }
    #[doc = "Bits 16:25 - < end page of NO-RTDEC region 2"]
    #[inline(always)]
    pub fn nodec2_epage(&mut self) -> Nodec2EpageW<'_, Nodec2Spec> {
        Nodec2EpageW::new(self, 16)
    }
}
#[doc = "< FMC NO-RTDEC region register 2\n\nYou can [`read`](crate::Reg::read) this register and get [`nodec2::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`nodec2::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Nodec2Spec;
impl crate::RegisterSpec for Nodec2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`nodec2::R`](R) reader structure"]
impl crate::Readable for Nodec2Spec {}
#[doc = "`write(|w| ..)` method takes [`nodec2::W`](W) writer structure"]
impl crate::Writable for Nodec2Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets nodec2 to value 0"]
impl crate::Resettable for Nodec2Spec {}
