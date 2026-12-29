#[doc = "Register `CH%s_HPOINT` reader"]
pub type R = crate::R<ChHpointSpec>;
#[doc = "Register `CH%s_HPOINT` writer"]
pub type W = crate::W<ChHpointSpec>;
#[doc = "Field `HPOINT` reader - reg_hpoint_lsch0."]
pub type HpointR = crate::FieldReader<u16>;
#[doc = "Field `HPOINT` writer - reg_hpoint_lsch0."]
pub type HpointW<'a, REG> = crate::FieldWriter<'a, REG, 14, u16>;
impl R {
    #[doc = "Bits 0:13 - reg_hpoint_lsch0."]
    #[inline(always)]
    pub fn hpoint(&self) -> HpointR {
        HpointR::new((self.bits & 0x3fff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:13 - reg_hpoint_lsch0."]
    #[inline(always)]
    pub fn hpoint(&mut self) -> HpointW<'_, ChHpointSpec> {
        HpointW::new(self, 0)
    }
}
#[doc = "LEDC_LSCH%s_HPOINT.\n\nYou can [`read`](crate::Reg::read) this register and get [`ch_hpoint::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ch_hpoint::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ChHpointSpec;
impl crate::RegisterSpec for ChHpointSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ch_hpoint::R`](R) reader structure"]
impl crate::Readable for ChHpointSpec {}
#[doc = "`write(|w| ..)` method takes [`ch_hpoint::W`](W) writer structure"]
impl crate::Writable for ChHpointSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CH%s_HPOINT to value 0"]
impl crate::Resettable for ChHpointSpec {}
