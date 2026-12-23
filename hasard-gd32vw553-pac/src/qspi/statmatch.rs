#[doc = "Register `statmatch` reader"]
pub type R = crate::R<StatmatchSpec>;
#[doc = "Register `statmatch` writer"]
pub type W = crate::W<StatmatchSpec>;
#[doc = "Field `match` reader - < status match"]
pub type MatchR = crate::FieldReader<u32>;
#[doc = "Field `match` writer - < status match"]
pub type MatchW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - < status match"]
    #[inline(always)]
    pub fn match_(&self) -> MatchR {
        MatchR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - < status match"]
    #[inline(always)]
    pub fn match_(&mut self) -> MatchW<'_, StatmatchSpec> {
        MatchW::new(self, 0)
    }
}
#[doc = "< QSPI status match register\n\nYou can [`read`](crate::Reg::read) this register and get [`statmatch::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`statmatch::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct StatmatchSpec;
impl crate::RegisterSpec for StatmatchSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`statmatch::R`](R) reader structure"]
impl crate::Readable for StatmatchSpec {}
#[doc = "`write(|w| ..)` method takes [`statmatch::W`](W) writer structure"]
impl crate::Writable for StatmatchSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets statmatch to value 0"]
impl crate::Resettable for StatmatchSpec {}
