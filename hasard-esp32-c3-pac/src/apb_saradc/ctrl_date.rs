#[doc = "Register `CTRL_DATE` reader"]
pub type R = crate::R<CtrlDateSpec>;
#[doc = "Register `CTRL_DATE` writer"]
pub type W = crate::W<CtrlDateSpec>;
#[doc = "Field `DATE` reader - version"]
pub type DateR = crate::FieldReader<u32>;
#[doc = "Field `DATE` writer - version"]
pub type DateW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - version"]
    #[inline(always)]
    pub fn date(&self) -> DateR {
        DateR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - version"]
    #[inline(always)]
    pub fn date(&mut self) -> DateW<'_, CtrlDateSpec> {
        DateW::new(self, 0)
    }
}
#[doc = "version\n\nYou can [`read`](crate::Reg::read) this register and get [`ctrl_date::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctrl_date::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CtrlDateSpec;
impl crate::RegisterSpec for CtrlDateSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ctrl_date::R`](R) reader structure"]
impl crate::Readable for CtrlDateSpec {}
#[doc = "`write(|w| ..)` method takes [`ctrl_date::W`](W) writer structure"]
impl crate::Writable for CtrlDateSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CTRL_DATE to value 0x0200_7171"]
impl crate::Resettable for CtrlDateSpec {
    const RESET_VALUE: u32 = 0x0200_7171;
}
