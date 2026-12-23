#[doc = "Register `ctl` reader"]
pub type R = crate::R<CtlSpec>;
#[doc = "Register `ctl` writer"]
pub type W = crate::W<CtlSpec>;
#[doc = "Field `cmd` reader - < FWDGT command value"]
pub type CmdR = crate::FieldReader<u16>;
#[doc = "Field `cmd` writer - < FWDGT command value"]
pub type CmdW<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
impl R {
    #[doc = "Bits 0:15 - < FWDGT command value"]
    #[inline(always)]
    pub fn cmd(&self) -> CmdR {
        CmdR::new((self.bits & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15 - < FWDGT command value"]
    #[inline(always)]
    pub fn cmd(&mut self) -> CmdW<'_, CtlSpec> {
        CmdW::new(self, 0)
    }
}
#[doc = "< FWDGT control register\n\nYou can [`read`](crate::Reg::read) this register and get [`ctl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CtlSpec;
impl crate::RegisterSpec for CtlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ctl::R`](R) reader structure"]
impl crate::Readable for CtlSpec {}
#[doc = "`write(|w| ..)` method takes [`ctl::W`](W) writer structure"]
impl crate::Writable for CtlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ctl to value 0"]
impl crate::Resettable for CtlSpec {}
