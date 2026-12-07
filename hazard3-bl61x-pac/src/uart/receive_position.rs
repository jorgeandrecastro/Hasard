#[doc = "Register `receive_position` reader"]
pub type R = crate::R<ReceivePositionSpec>;
#[doc = "Register `receive_position` writer"]
pub type W = crate::W<ReceivePositionSpec>;
#[doc = "Field `start` reader - Start position of received pulse recovered from IR signal"]
pub type StartR = crate::FieldReader<u16>;
#[doc = "Field `start` writer - Start position of received pulse recovered from IR signal"]
pub type StartW<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
impl R {
    #[doc = "Bits 0:15 - Start position of received pulse recovered from IR signal"]
    #[inline(always)]
    pub fn start(&self) -> StartR {
        StartR::new((self.bits & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15 - Start position of received pulse recovered from IR signal"]
    #[inline(always)]
    pub fn start(&mut self) -> StartW<'_, ReceivePositionSpec> {
        StartW::new(self, 0)
    }
}
#[doc = "IR-mode receive position control\n\nYou can [`read`](crate::Reg::read) this register and get [`receive_position::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`receive_position::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ReceivePositionSpec;
impl crate::RegisterSpec for ReceivePositionSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`receive_position::R`](R) reader structure"]
impl crate::Readable for ReceivePositionSpec {}
#[doc = "`write(|w| ..)` method takes [`receive_position::W`](W) writer structure"]
impl crate::Writable for ReceivePositionSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets receive_position to value 0x6f"]
impl crate::Resettable for ReceivePositionSpec {
    const RESET_VALUE: u32 = 0x6f;
}
