#[doc = "Register `REG_DATE` reader"]
pub type R = crate::R<RegDateSpec>;
#[doc = "Register `REG_DATE` writer"]
pub type W = crate::W<RegDateSpec>;
#[doc = "Field `DATE` reader - version information"]
pub type DateR = crate::FieldReader<u32>;
#[doc = "Field `DATE` writer - version information"]
pub type DateW<'a, REG> = crate::FieldWriter<'a, REG, 28, u32>;
impl R {
    #[doc = "Bits 0:27 - version information"]
    #[inline(always)]
    pub fn date(&self) -> DateR {
        DateR::new(self.bits & 0x0fff_ffff)
    }
}
impl W {
    #[doc = "Bits 0:27 - version information"]
    #[inline(always)]
    pub fn date(&mut self) -> DateW<'_, RegDateSpec> {
        DateW::new(self, 0)
    }
}
#[doc = "This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`reg_date::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`reg_date::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RegDateSpec;
impl crate::RegisterSpec for RegDateSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`reg_date::R`](R) reader structure"]
impl crate::Readable for RegDateSpec {}
#[doc = "`write(|w| ..)` method takes [`reg_date::W`](W) writer structure"]
impl crate::Writable for RegDateSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets REG_DATE to value 0x0200_7160"]
impl crate::Resettable for RegDateSpec {
    const RESET_VALUE: u32 = 0x0200_7160;
}
