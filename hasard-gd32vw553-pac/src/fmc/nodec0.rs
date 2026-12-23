#[doc = "Register `nodec0` reader"]
pub type R = crate::R<Nodec0Spec>;
#[doc = "Register `nodec0` writer"]
pub type W = crate::W<Nodec0Spec>;
#[doc = "Field `nodec0_spage` reader - < start page of NO-RTDEC region 0"]
pub type Nodec0SpageR = crate::FieldReader<u16>;
#[doc = "Field `nodec0_spage` writer - < start page of NO-RTDEC region 0"]
pub type Nodec0SpageW<'a, REG> = crate::FieldWriter<'a, REG, 10, u16>;
#[doc = "Field `nodec0_epage` reader - < end page of NO-RTDEC region 0"]
pub type Nodec0EpageR = crate::FieldReader<u16>;
#[doc = "Field `nodec0_epage` writer - < end page of NO-RTDEC region 0"]
pub type Nodec0EpageW<'a, REG> = crate::FieldWriter<'a, REG, 10, u16>;
impl R {
    #[doc = "Bits 0:9 - < start page of NO-RTDEC region 0"]
    #[inline(always)]
    pub fn nodec0_spage(&self) -> Nodec0SpageR {
        Nodec0SpageR::new((self.bits & 0x03ff) as u16)
    }
    #[doc = "Bits 16:25 - < end page of NO-RTDEC region 0"]
    #[inline(always)]
    pub fn nodec0_epage(&self) -> Nodec0EpageR {
        Nodec0EpageR::new(((self.bits >> 16) & 0x03ff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:9 - < start page of NO-RTDEC region 0"]
    #[inline(always)]
    pub fn nodec0_spage(&mut self) -> Nodec0SpageW<'_, Nodec0Spec> {
        Nodec0SpageW::new(self, 0)
    }
    #[doc = "Bits 16:25 - < end page of NO-RTDEC region 0"]
    #[inline(always)]
    pub fn nodec0_epage(&mut self) -> Nodec0EpageW<'_, Nodec0Spec> {
        Nodec0EpageW::new(self, 16)
    }
}
#[doc = "< FMC NO-RTDEC region register 0\n\nYou can [`read`](crate::Reg::read) this register and get [`nodec0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`nodec0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Nodec0Spec;
impl crate::RegisterSpec for Nodec0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`nodec0::R`](R) reader structure"]
impl crate::Readable for Nodec0Spec {}
#[doc = "`write(|w| ..)` method takes [`nodec0::W`](W) writer structure"]
impl crate::Writable for Nodec0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets nodec0 to value 0"]
impl crate::Resettable for Nodec0Spec {}
