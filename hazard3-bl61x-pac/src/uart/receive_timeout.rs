#[doc = "Register `receive_timeout` reader"]
pub type R = crate::R<ReceiveTimeoutSpec>;
#[doc = "Register `receive_timeout` writer"]
pub type W = crate::W<ReceiveTimeoutSpec>;
#[doc = "Field `value` reader - Timeout interrupt triggering value by bits received"]
pub type ValueR = crate::FieldReader;
#[doc = "Field `value` writer - Timeout interrupt triggering value by bits received"]
pub type ValueW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
impl R {
    #[doc = "Bits 0:7 - Timeout interrupt triggering value by bits received"]
    #[inline(always)]
    pub fn value(&self) -> ValueR {
        ValueR::new((self.bits & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7 - Timeout interrupt triggering value by bits received"]
    #[inline(always)]
    pub fn value(&mut self) -> ValueW<'_, ReceiveTimeoutSpec> {
        ValueW::new(self, 0)
    }
}
#[doc = "Receive Time-Out interrupt control\n\nYou can [`read`](crate::Reg::read) this register and get [`receive_timeout::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`receive_timeout::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ReceiveTimeoutSpec;
impl crate::RegisterSpec for ReceiveTimeoutSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`receive_timeout::R`](R) reader structure"]
impl crate::Readable for ReceiveTimeoutSpec {}
#[doc = "`write(|w| ..)` method takes [`receive_timeout::W`](W) writer structure"]
impl crate::Writable for ReceiveTimeoutSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets receive_timeout to value 0x0f"]
impl crate::Resettable for ReceiveTimeoutSpec {
    const RESET_VALUE: u32 = 0x0f;
}
