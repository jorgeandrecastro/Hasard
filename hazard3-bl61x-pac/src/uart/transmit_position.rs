#[doc = "Register `transmit_position` reader"]
pub type R = crate::R<TransmitPositionSpec>;
#[doc = "Register `transmit_position` writer"]
pub type W = crate::W<TransmitPositionSpec>;
#[doc = "Field `start` reader - Start position of transmit IR pulse"]
pub type StartR = crate::FieldReader<u16>;
#[doc = "Field `start` writer - Start position of transmit IR pulse"]
pub type StartW<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
#[doc = "Field `stop` reader - Stop position of transmit IR pulse"]
pub type StopR = crate::FieldReader<u16>;
#[doc = "Field `stop` writer - Stop position of transmit IR pulse"]
pub type StopW<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
impl R {
    #[doc = "Bits 0:15 - Start position of transmit IR pulse"]
    #[inline(always)]
    pub fn start(&self) -> StartR {
        StartR::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31 - Stop position of transmit IR pulse"]
    #[inline(always)]
    pub fn stop(&self) -> StopR {
        StopR::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15 - Start position of transmit IR pulse"]
    #[inline(always)]
    pub fn start(&mut self) -> StartW<'_, TransmitPositionSpec> {
        StartW::new(self, 0)
    }
    #[doc = "Bits 16:31 - Stop position of transmit IR pulse"]
    #[inline(always)]
    pub fn stop(&mut self) -> StopW<'_, TransmitPositionSpec> {
        StopW::new(self, 16)
    }
}
#[doc = "IR-mode transmit position control\n\nYou can [`read`](crate::Reg::read) this register and get [`transmit_position::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`transmit_position::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TransmitPositionSpec;
impl crate::RegisterSpec for TransmitPositionSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`transmit_position::R`](R) reader structure"]
impl crate::Readable for TransmitPositionSpec {}
#[doc = "`write(|w| ..)` method takes [`transmit_position::W`](W) writer structure"]
impl crate::Writable for TransmitPositionSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets transmit_position to value 0x009f_0070"]
impl crate::Resettable for TransmitPositionSpec {
    const RESET_VALUE: u32 = 0x009f_0070;
}
