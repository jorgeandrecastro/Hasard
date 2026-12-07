#[doc = "Register `pulse_tolerance` reader"]
pub type R = crate::R<PulseToleranceSpec>;
#[doc = "Register `pulse_tolerance` writer"]
pub type W = crate::W<PulseToleranceSpec>;
#[doc = "Field `by_five_five` reader - Pulse width tolerance of auto baudrate detection using codeword 0x55"]
pub type ByFiveFiveR = crate::FieldReader;
#[doc = "Field `by_five_five` writer - Pulse width tolerance of auto baudrate detection using codeword 0x55"]
pub type ByFiveFiveW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
impl R {
    #[doc = "Bits 0:7 - Pulse width tolerance of auto baudrate detection using codeword 0x55"]
    #[inline(always)]
    pub fn by_five_five(&self) -> ByFiveFiveR {
        ByFiveFiveR::new((self.bits & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7 - Pulse width tolerance of auto baudrate detection using codeword 0x55"]
    #[inline(always)]
    pub fn by_five_five(&mut self) -> ByFiveFiveW<'_, PulseToleranceSpec> {
        ByFiveFiveW::new(self, 0)
    }
}
#[doc = "Pulse width tolerance for auto baudrate\n\nYou can [`read`](crate::Reg::read) this register and get [`pulse_tolerance::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pulse_tolerance::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PulseToleranceSpec;
impl crate::RegisterSpec for PulseToleranceSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pulse_tolerance::R`](R) reader structure"]
impl crate::Readable for PulseToleranceSpec {}
#[doc = "`write(|w| ..)` method takes [`pulse_tolerance::W`](W) writer structure"]
impl crate::Writable for PulseToleranceSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets pulse_tolerance to value 0x03"]
impl crate::Resettable for PulseToleranceSpec {
    const RESET_VALUE: u32 = 0x03;
}
