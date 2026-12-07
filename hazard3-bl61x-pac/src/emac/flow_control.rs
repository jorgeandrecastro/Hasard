#[doc = "Register `flow_control` reader"]
pub type R = crate::R<FlowControlSpec>;
#[doc = "Register `flow_control` writer"]
pub type W = crate::W<FlowControlSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "Control frame function register\n\nYou can [`read`](crate::Reg::read) this register and get [`flow_control::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`flow_control::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct FlowControlSpec;
impl crate::RegisterSpec for FlowControlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`flow_control::R`](R) reader structure"]
impl crate::Readable for FlowControlSpec {}
#[doc = "`write(|w| ..)` method takes [`flow_control::W`](W) writer structure"]
impl crate::Writable for FlowControlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets flow_control to value 0"]
impl crate::Resettable for FlowControlSpec {}
