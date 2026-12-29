#[doc = "Register `REDCY_SIG0` reader"]
pub type R = crate::R<RedcySig0Spec>;
#[doc = "Register `REDCY_SIG0` writer"]
pub type W = crate::W<RedcySig0Spec>;
#[doc = "Field `REDCY_SIG0` reader - reg_redcy_sig0"]
pub type RedcySig0R = crate::FieldReader<u32>;
#[doc = "Field `REDCY_SIG0` writer - reg_redcy_sig0"]
pub type RedcySig0W<'a, REG> = crate::FieldWriter<'a, REG, 31, u32>;
#[doc = "Field `REDCY_ANDOR` reader - reg_redcy_andor"]
pub type RedcyAndorR = crate::BitReader;
impl R {
    #[doc = "Bits 0:30 - reg_redcy_sig0"]
    #[inline(always)]
    pub fn redcy_sig0(&self) -> RedcySig0R {
        RedcySig0R::new(self.bits & 0x7fff_ffff)
    }
    #[doc = "Bit 31 - reg_redcy_andor"]
    #[inline(always)]
    pub fn redcy_andor(&self) -> RedcyAndorR {
        RedcyAndorR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:30 - reg_redcy_sig0"]
    #[inline(always)]
    pub fn redcy_sig0(&mut self) -> RedcySig0W<'_, RedcySig0Spec> {
        RedcySig0W::new(self, 0)
    }
}
#[doc = "APB_CTRL_REDCY_SIG0_REG_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`redcy_sig0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`redcy_sig0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RedcySig0Spec;
impl crate::RegisterSpec for RedcySig0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`redcy_sig0::R`](R) reader structure"]
impl crate::Readable for RedcySig0Spec {}
#[doc = "`write(|w| ..)` method takes [`redcy_sig0::W`](W) writer structure"]
impl crate::Writable for RedcySig0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets REDCY_SIG0 to value 0"]
impl crate::Resettable for RedcySig0Spec {}
