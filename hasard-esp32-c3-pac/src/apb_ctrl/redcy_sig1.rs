#[doc = "Register `REDCY_SIG1` reader"]
pub type R = crate::R<RedcySig1Spec>;
#[doc = "Register `REDCY_SIG1` writer"]
pub type W = crate::W<RedcySig1Spec>;
#[doc = "Field `REDCY_SIG1` reader - reg_redcy_sig1"]
pub type RedcySig1R = crate::FieldReader<u32>;
#[doc = "Field `REDCY_SIG1` writer - reg_redcy_sig1"]
pub type RedcySig1W<'a, REG> = crate::FieldWriter<'a, REG, 31, u32>;
#[doc = "Field `REDCY_NANDOR` reader - reg_redcy_nandor"]
pub type RedcyNandorR = crate::BitReader;
impl R {
    #[doc = "Bits 0:30 - reg_redcy_sig1"]
    #[inline(always)]
    pub fn redcy_sig1(&self) -> RedcySig1R {
        RedcySig1R::new(self.bits & 0x7fff_ffff)
    }
    #[doc = "Bit 31 - reg_redcy_nandor"]
    #[inline(always)]
    pub fn redcy_nandor(&self) -> RedcyNandorR {
        RedcyNandorR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:30 - reg_redcy_sig1"]
    #[inline(always)]
    pub fn redcy_sig1(&mut self) -> RedcySig1W<'_, RedcySig1Spec> {
        RedcySig1W::new(self, 0)
    }
}
#[doc = "APB_CTRL_REDCY_SIG1_REG_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`redcy_sig1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`redcy_sig1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RedcySig1Spec;
impl crate::RegisterSpec for RedcySig1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`redcy_sig1::R`](R) reader structure"]
impl crate::Readable for RedcySig1Spec {}
#[doc = "`write(|w| ..)` method takes [`redcy_sig1::W`](W) writer structure"]
impl crate::Writable for RedcySig1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets REDCY_SIG1 to value 0"]
impl crate::Resettable for RedcySig1Spec {}
