#[doc = "Register `tmout` reader"]
pub type R = crate::R<TmoutSpec>;
#[doc = "Register `tmout` writer"]
pub type W = crate::W<TmoutSpec>;
#[doc = "Field `tmoutcyc` reader - < timeout cycle"]
pub type TmoutcycR = crate::FieldReader<u16>;
#[doc = "Field `tmoutcyc` writer - < timeout cycle"]
pub type TmoutcycW<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
impl R {
    #[doc = "Bits 0:15 - < timeout cycle"]
    #[inline(always)]
    pub fn tmoutcyc(&self) -> TmoutcycR {
        TmoutcycR::new((self.bits & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15 - < timeout cycle"]
    #[inline(always)]
    pub fn tmoutcyc(&mut self) -> TmoutcycW<'_, TmoutSpec> {
        TmoutcycW::new(self, 0)
    }
}
#[doc = "< QSPI timeout register\n\nYou can [`read`](crate::Reg::read) this register and get [`tmout::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tmout::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TmoutSpec;
impl crate::RegisterSpec for TmoutSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`tmout::R`](R) reader structure"]
impl crate::Readable for TmoutSpec {}
#[doc = "`write(|w| ..)` method takes [`tmout::W`](W) writer structure"]
impl crate::Writable for TmoutSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets tmout to value 0"]
impl crate::Resettable for TmoutSpec {}
