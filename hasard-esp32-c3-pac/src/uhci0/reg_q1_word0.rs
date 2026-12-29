#[doc = "Register `REG_Q1_WORD0` reader"]
pub type R = crate::R<RegQ1Word0Spec>;
#[doc = "Register `REG_Q1_WORD0` writer"]
pub type W = crate::W<RegQ1Word0Spec>;
#[doc = "Field `SEND_Q1_WORD0` reader - a"]
pub type SendQ1Word0R = crate::FieldReader<u32>;
#[doc = "Field `SEND_Q1_WORD0` writer - a"]
pub type SendQ1Word0W<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - a"]
    #[inline(always)]
    pub fn send_q1_word0(&self) -> SendQ1Word0R {
        SendQ1Word0R::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - a"]
    #[inline(always)]
    pub fn send_q1_word0(&mut self) -> SendQ1Word0W<'_, RegQ1Word0Spec> {
        SendQ1Word0W::new(self, 0)
    }
}
#[doc = "a\n\nYou can [`read`](crate::Reg::read) this register and get [`reg_q1_word0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`reg_q1_word0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RegQ1Word0Spec;
impl crate::RegisterSpec for RegQ1Word0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`reg_q1_word0::R`](R) reader structure"]
impl crate::Readable for RegQ1Word0Spec {}
#[doc = "`write(|w| ..)` method takes [`reg_q1_word0::W`](W) writer structure"]
impl crate::Writable for RegQ1Word0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets REG_Q1_WORD0 to value 0"]
impl crate::Resettable for RegQ1Word0Spec {}
