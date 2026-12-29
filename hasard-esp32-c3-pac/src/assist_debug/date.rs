#[doc = "Register `DATE` reader"]
pub type R = crate::R<DateSpec>;
#[doc = "Register `DATE` writer"]
pub type W = crate::W<DateSpec>;
#[doc = "Field `ASSIST_DEBUG_DATE` reader - reg_assist_debug_date"]
pub type AssistDebugDateR = crate::FieldReader<u32>;
#[doc = "Field `ASSIST_DEBUG_DATE` writer - reg_assist_debug_date"]
pub type AssistDebugDateW<'a, REG> = crate::FieldWriter<'a, REG, 28, u32>;
impl R {
    #[doc = "Bits 0:27 - reg_assist_debug_date"]
    #[inline(always)]
    pub fn assist_debug_date(&self) -> AssistDebugDateR {
        AssistDebugDateR::new(self.bits & 0x0fff_ffff)
    }
}
impl W {
    #[doc = "Bits 0:27 - reg_assist_debug_date"]
    #[inline(always)]
    pub fn assist_debug_date(&mut self) -> AssistDebugDateW<'_, DateSpec> {
        AssistDebugDateW::new(self, 0)
    }
}
#[doc = "ASSIST_DEBUG_DATE_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`date::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`date::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DateSpec;
impl crate::RegisterSpec for DateSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`date::R`](R) reader structure"]
impl crate::Readable for DateSpec {}
#[doc = "`write(|w| ..)` method takes [`date::W`](W) writer structure"]
impl crate::Writable for DateSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DATE to value 0x0200_8010"]
impl crate::Resettable for DateSpec {
    const RESET_VALUE: u32 = 0x0200_8010;
}
