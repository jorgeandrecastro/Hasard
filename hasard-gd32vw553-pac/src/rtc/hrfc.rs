#[doc = "Register `hrfc` reader"]
pub type R = crate::R<HrfcSpec>;
#[doc = "Register `hrfc` writer"]
pub type W = crate::W<HrfcSpec>;
#[doc = "Field `cmsk` reader - < calibration mask number"]
pub type CmskR = crate::FieldReader<u16>;
#[doc = "Field `cmsk` writer - < calibration mask number"]
pub type CmskW<'a, REG> = crate::FieldWriter<'a, REG, 9, u16>;
#[doc = "Field `cwnd16` reader - < frequency compensation window 16 second selected"]
pub type Cwnd16R = crate::BitReader;
#[doc = "Field `cwnd16` writer - < frequency compensation window 16 second selected"]
pub type Cwnd16W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `cwnd8` reader - < frequency compensation window 8 second selected"]
pub type Cwnd8R = crate::BitReader;
#[doc = "Field `cwnd8` writer - < frequency compensation window 8 second selected"]
pub type Cwnd8W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `freqi` reader - < increase RTC frequency by 488.5ppm"]
pub type FreqiR = crate::BitReader;
#[doc = "Field `freqi` writer - < increase RTC frequency by 488.5ppm"]
pub type FreqiW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:8 - < calibration mask number"]
    #[inline(always)]
    pub fn cmsk(&self) -> CmskR {
        CmskR::new((self.bits & 0x01ff) as u16)
    }
    #[doc = "Bit 13 - < frequency compensation window 16 second selected"]
    #[inline(always)]
    pub fn cwnd16(&self) -> Cwnd16R {
        Cwnd16R::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - < frequency compensation window 8 second selected"]
    #[inline(always)]
    pub fn cwnd8(&self) -> Cwnd8R {
        Cwnd8R::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - < increase RTC frequency by 488.5ppm"]
    #[inline(always)]
    pub fn freqi(&self) -> FreqiR {
        FreqiR::new(((self.bits >> 15) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:8 - < calibration mask number"]
    #[inline(always)]
    pub fn cmsk(&mut self) -> CmskW<'_, HrfcSpec> {
        CmskW::new(self, 0)
    }
    #[doc = "Bit 13 - < frequency compensation window 16 second selected"]
    #[inline(always)]
    pub fn cwnd16(&mut self) -> Cwnd16W<'_, HrfcSpec> {
        Cwnd16W::new(self, 13)
    }
    #[doc = "Bit 14 - < frequency compensation window 8 second selected"]
    #[inline(always)]
    pub fn cwnd8(&mut self) -> Cwnd8W<'_, HrfcSpec> {
        Cwnd8W::new(self, 14)
    }
    #[doc = "Bit 15 - < increase RTC frequency by 488.5ppm"]
    #[inline(always)]
    pub fn freqi(&mut self) -> FreqiW<'_, HrfcSpec> {
        FreqiW::new(self, 15)
    }
}
#[doc = "< RTC high resolution frequency compensation registor\n\nYou can [`read`](crate::Reg::read) this register and get [`hrfc::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`hrfc::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct HrfcSpec;
impl crate::RegisterSpec for HrfcSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`hrfc::R`](R) reader structure"]
impl crate::Readable for HrfcSpec {}
#[doc = "`write(|w| ..)` method takes [`hrfc::W`](W) writer structure"]
impl crate::Writable for HrfcSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets hrfc to value 0"]
impl crate::Resettable for HrfcSpec {}
