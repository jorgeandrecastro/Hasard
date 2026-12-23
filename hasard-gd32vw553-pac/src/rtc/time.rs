#[doc = "Register `time` reader"]
pub type R = crate::R<TimeSpec>;
#[doc = "Register `time` writer"]
pub type W = crate::W<TimeSpec>;
#[doc = "Field `scu` reader - < second units in BCD code"]
pub type ScuR = crate::FieldReader;
#[doc = "Field `scu` writer - < second units in BCD code"]
pub type ScuW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `sct` reader - < second tens in BCD code"]
pub type SctR = crate::FieldReader;
#[doc = "Field `sct` writer - < second tens in BCD code"]
pub type SctW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `mnu` reader - < minute units in BCD code"]
pub type MnuR = crate::FieldReader;
#[doc = "Field `mnu` writer - < minute units in BCD code"]
pub type MnuW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `mnt` reader - < minute tens in BCD code"]
pub type MntR = crate::FieldReader;
#[doc = "Field `mnt` writer - < minute tens in BCD code"]
pub type MntW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `hru` reader - < hour units in BCD code"]
pub type HruR = crate::FieldReader;
#[doc = "Field `hru` writer - < hour units in BCD code"]
pub type HruW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `hrt` reader - < hour tens in BCD code"]
pub type HrtR = crate::FieldReader;
#[doc = "Field `hrt` writer - < hour tens in BCD code"]
pub type HrtW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `pm` reader - < AM/PM notation"]
pub type PmR = crate::BitReader;
#[doc = "Field `pm` writer - < AM/PM notation"]
pub type PmW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:3 - < second units in BCD code"]
    #[inline(always)]
    pub fn scu(&self) -> ScuR {
        ScuR::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:6 - < second tens in BCD code"]
    #[inline(always)]
    pub fn sct(&self) -> SctR {
        SctR::new(((self.bits >> 4) & 7) as u8)
    }
    #[doc = "Bits 8:11 - < minute units in BCD code"]
    #[inline(always)]
    pub fn mnu(&self) -> MnuR {
        MnuR::new(((self.bits >> 8) & 0x0f) as u8)
    }
    #[doc = "Bits 12:14 - < minute tens in BCD code"]
    #[inline(always)]
    pub fn mnt(&self) -> MntR {
        MntR::new(((self.bits >> 12) & 7) as u8)
    }
    #[doc = "Bits 16:19 - < hour units in BCD code"]
    #[inline(always)]
    pub fn hru(&self) -> HruR {
        HruR::new(((self.bits >> 16) & 0x0f) as u8)
    }
    #[doc = "Bits 20:21 - < hour tens in BCD code"]
    #[inline(always)]
    pub fn hrt(&self) -> HrtR {
        HrtR::new(((self.bits >> 20) & 3) as u8)
    }
    #[doc = "Bit 22 - < AM/PM notation"]
    #[inline(always)]
    pub fn pm(&self) -> PmR {
        PmR::new(((self.bits >> 22) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:3 - < second units in BCD code"]
    #[inline(always)]
    pub fn scu(&mut self) -> ScuW<'_, TimeSpec> {
        ScuW::new(self, 0)
    }
    #[doc = "Bits 4:6 - < second tens in BCD code"]
    #[inline(always)]
    pub fn sct(&mut self) -> SctW<'_, TimeSpec> {
        SctW::new(self, 4)
    }
    #[doc = "Bits 8:11 - < minute units in BCD code"]
    #[inline(always)]
    pub fn mnu(&mut self) -> MnuW<'_, TimeSpec> {
        MnuW::new(self, 8)
    }
    #[doc = "Bits 12:14 - < minute tens in BCD code"]
    #[inline(always)]
    pub fn mnt(&mut self) -> MntW<'_, TimeSpec> {
        MntW::new(self, 12)
    }
    #[doc = "Bits 16:19 - < hour units in BCD code"]
    #[inline(always)]
    pub fn hru(&mut self) -> HruW<'_, TimeSpec> {
        HruW::new(self, 16)
    }
    #[doc = "Bits 20:21 - < hour tens in BCD code"]
    #[inline(always)]
    pub fn hrt(&mut self) -> HrtW<'_, TimeSpec> {
        HrtW::new(self, 20)
    }
    #[doc = "Bit 22 - < AM/PM notation"]
    #[inline(always)]
    pub fn pm(&mut self) -> PmW<'_, TimeSpec> {
        PmW::new(self, 22)
    }
}
#[doc = "< RTC time of day register\n\nYou can [`read`](crate::Reg::read) this register and get [`time::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`time::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TimeSpec;
impl crate::RegisterSpec for TimeSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`time::R`](R) reader structure"]
impl crate::Readable for TimeSpec {}
#[doc = "`write(|w| ..)` method takes [`time::W`](W) writer structure"]
impl crate::Writable for TimeSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets time to value 0"]
impl crate::Resettable for TimeSpec {}
