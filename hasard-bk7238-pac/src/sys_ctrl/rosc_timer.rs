#[doc = "Register `rosc_timer` reader"]
pub type R = crate::R<RoscTimerSpec>;
#[doc = "Register `rosc_timer` writer"]
pub type W = crate::W<RoscTimerSpec>;
#[doc = "Field `rosc_timer_enable_bit` reader - "]
pub type RoscTimerEnableBitR = crate::BitReader;
#[doc = "Field `rosc_timer_enable_bit` writer - "]
pub type RoscTimerEnableBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `rosc_timer_int_status_bit` reader - "]
pub type RoscTimerIntStatusBitR = crate::BitReader;
#[doc = "Field `rosc_timer_int_status_bit` writer - "]
pub type RoscTimerIntStatusBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `rosc_timer_period` reader - "]
pub type RoscTimerPeriodR = crate::FieldReader<u16>;
#[doc = "Field `rosc_timer_period` writer - "]
pub type RoscTimerPeriodW<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn rosc_timer_enable_bit(&self) -> RoscTimerEnableBitR {
        RoscTimerEnableBitR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn rosc_timer_int_status_bit(&self) -> RoscTimerIntStatusBitR {
        RoscTimerIntStatusBitR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bits 16:31"]
    #[inline(always)]
    pub fn rosc_timer_period(&self) -> RoscTimerPeriodR {
        RoscTimerPeriodR::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn rosc_timer_enable_bit(&mut self) -> RoscTimerEnableBitW<'_, RoscTimerSpec> {
        RoscTimerEnableBitW::new(self, 0)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn rosc_timer_int_status_bit(&mut self) -> RoscTimerIntStatusBitW<'_, RoscTimerSpec> {
        RoscTimerIntStatusBitW::new(self, 8)
    }
    #[doc = "Bits 16:31"]
    #[inline(always)]
    pub fn rosc_timer_period(&mut self) -> RoscTimerPeriodW<'_, RoscTimerSpec> {
        RoscTimerPeriodW::new(self, 16)
    }
}
#[doc = "rosc_timer register\n\nYou can [`read`](crate::Reg::read) this register and get [`rosc_timer::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rosc_timer::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RoscTimerSpec;
impl crate::RegisterSpec for RoscTimerSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rosc_timer::R`](R) reader structure"]
impl crate::Readable for RoscTimerSpec {}
#[doc = "`write(|w| ..)` method takes [`rosc_timer::W`](W) writer structure"]
impl crate::Writable for RoscTimerSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets rosc_timer to value 0"]
impl crate::Resettable for RoscTimerSpec {}
