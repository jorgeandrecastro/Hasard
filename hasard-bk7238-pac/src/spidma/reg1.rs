#[doc = "Register `reg1` reader"]
pub type R = crate::R<Reg1Spec>;
#[doc = "Register `reg1` writer"]
pub type W = crate::W<Reg1Spec>;
#[doc = "Field `spidma_reg1_timeout` reader - "]
pub type SpidmaReg1TimeoutR = crate::FieldReader<u32>;
#[doc = "Field `spidma_reg1_timeout` writer - "]
pub type SpidmaReg1TimeoutW<'a, REG> = crate::FieldWriter<'a, REG, 24, u32>;
impl R {
    #[doc = "Bits 0:23"]
    #[inline(always)]
    pub fn spidma_reg1_timeout(&self) -> SpidmaReg1TimeoutR {
        SpidmaReg1TimeoutR::new(self.bits & 0x00ff_ffff)
    }
}
impl W {
    #[doc = "Bits 0:23"]
    #[inline(always)]
    pub fn spidma_reg1_timeout(&mut self) -> SpidmaReg1TimeoutW<'_, Reg1Spec> {
        SpidmaReg1TimeoutW::new(self, 0)
    }
}
#[doc = "reg1 register\n\nYou can [`read`](crate::Reg::read) this register and get [`reg1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`reg1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Reg1Spec;
impl crate::RegisterSpec for Reg1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`reg1::R`](R) reader structure"]
impl crate::Readable for Reg1Spec {}
#[doc = "`write(|w| ..)` method takes [`reg1::W`](W) writer structure"]
impl crate::Writable for Reg1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets reg1 to value 0"]
impl crate::Resettable for Reg1Spec {}
