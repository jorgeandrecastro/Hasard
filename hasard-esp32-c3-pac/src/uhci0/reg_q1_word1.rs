#[doc = "Register `REG_Q1_WORD1` reader"]
pub type R = crate::R<RegQ1Word1Spec>;
#[doc = "Register `REG_Q1_WORD1` writer"]
pub type W = crate::W<RegQ1Word1Spec>;
#[doc = "Field `SEND_Q1_WORD1` reader - a"]
pub type SendQ1Word1R = crate::FieldReader<u32>;
#[doc = "Field `SEND_Q1_WORD1` writer - a"]
pub type SendQ1Word1W<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - a"]
    #[inline(always)]
    pub fn send_q1_word1(&self) -> SendQ1Word1R {
        SendQ1Word1R::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - a"]
    #[inline(always)]
    pub fn send_q1_word1(&mut self) -> SendQ1Word1W<'_, RegQ1Word1Spec> {
        SendQ1Word1W::new(self, 0)
    }
}
#[doc = "a\n\nYou can [`read`](crate::Reg::read) this register and get [`reg_q1_word1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`reg_q1_word1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RegQ1Word1Spec;
impl crate::RegisterSpec for RegQ1Word1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`reg_q1_word1::R`](R) reader structure"]
impl crate::Readable for RegQ1Word1Spec {}
#[doc = "`write(|w| ..)` method takes [`reg_q1_word1::W`](W) writer structure"]
impl crate::Writable for RegQ1Word1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets REG_Q1_WORD1 to value 0"]
impl crate::Resettable for RegQ1Word1Spec {}
