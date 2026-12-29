#[doc = "Register `BUS_TIMING_1` reader"]
pub type R = crate::R<BusTiming1Spec>;
#[doc = "Register `BUS_TIMING_1` writer"]
pub type W = crate::W<BusTiming1Spec>;
#[doc = "Field `TIME_SEG1` reader - The width of PBS1."]
pub type TimeSeg1R = crate::FieldReader;
#[doc = "Field `TIME_SEG1` writer - The width of PBS1."]
pub type TimeSeg1W<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `TIME_SEG2` reader - The width of PBS2."]
pub type TimeSeg2R = crate::FieldReader;
#[doc = "Field `TIME_SEG2` writer - The width of PBS2."]
pub type TimeSeg2W<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `TIME_SAMP` reader - The number of sample points. 0: the bus is sampled once; 1: the bus is sampled three times"]
pub type TimeSampR = crate::BitReader;
#[doc = "Field `TIME_SAMP` writer - The number of sample points. 0: the bus is sampled once; 1: the bus is sampled three times"]
pub type TimeSampW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:3 - The width of PBS1."]
    #[inline(always)]
    pub fn time_seg1(&self) -> TimeSeg1R {
        TimeSeg1R::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:6 - The width of PBS2."]
    #[inline(always)]
    pub fn time_seg2(&self) -> TimeSeg2R {
        TimeSeg2R::new(((self.bits >> 4) & 7) as u8)
    }
    #[doc = "Bit 7 - The number of sample points. 0: the bus is sampled once; 1: the bus is sampled three times"]
    #[inline(always)]
    pub fn time_samp(&self) -> TimeSampR {
        TimeSampR::new(((self.bits >> 7) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:3 - The width of PBS1."]
    #[inline(always)]
    pub fn time_seg1(&mut self) -> TimeSeg1W<'_, BusTiming1Spec> {
        TimeSeg1W::new(self, 0)
    }
    #[doc = "Bits 4:6 - The width of PBS2."]
    #[inline(always)]
    pub fn time_seg2(&mut self) -> TimeSeg2W<'_, BusTiming1Spec> {
        TimeSeg2W::new(self, 4)
    }
    #[doc = "Bit 7 - The number of sample points. 0: the bus is sampled once; 1: the bus is sampled three times"]
    #[inline(always)]
    pub fn time_samp(&mut self) -> TimeSampW<'_, BusTiming1Spec> {
        TimeSampW::new(self, 7)
    }
}
#[doc = "Bus Timing Register 1\n\nYou can [`read`](crate::Reg::read) this register and get [`bus_timing_1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bus_timing_1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct BusTiming1Spec;
impl crate::RegisterSpec for BusTiming1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`bus_timing_1::R`](R) reader structure"]
impl crate::Readable for BusTiming1Spec {}
#[doc = "`write(|w| ..)` method takes [`bus_timing_1::W`](W) writer structure"]
impl crate::Writable for BusTiming1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets BUS_TIMING_1 to value 0"]
impl crate::Resettable for BusTiming1Spec {}
