#[doc = "Register `statmk` reader"]
pub type R = crate::R<StatmkSpec>;
#[doc = "Register `statmk` writer"]
pub type W = crate::W<StatmkSpec>;
#[doc = "Field `mask` reader - < status mask"]
pub type MaskR = crate::FieldReader<u32>;
#[doc = "Field `mask` writer - < status mask"]
pub type MaskW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - < status mask"]
    #[inline(always)]
    pub fn mask(&self) -> MaskR {
        MaskR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - < status mask"]
    #[inline(always)]
    pub fn mask(&mut self) -> MaskW<'_, StatmkSpec> {
        MaskW::new(self, 0)
    }
}
#[doc = "< QSPI status mask register\n\nYou can [`read`](crate::Reg::read) this register and get [`statmk::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`statmk::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct StatmkSpec;
impl crate::RegisterSpec for StatmkSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`statmk::R`](R) reader structure"]
impl crate::Readable for StatmkSpec {}
#[doc = "`write(|w| ..)` method takes [`statmk::W`](W) writer structure"]
impl crate::Writable for StatmkSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets statmk to value 0"]
impl crate::Resettable for StatmkSpec {}
