#[doc = "Register `ctl` reader"]
pub type R = crate::R<CtlSpec>;
#[doc = "Register `ctl` writer"]
pub type W = crate::W<CtlSpec>;
#[doc = "Field `wtcs` reader - < auto wakeup timer clock selection"]
pub type WtcsR = crate::FieldReader;
#[doc = "Field `wtcs` writer - < auto wakeup timer clock selection"]
pub type WtcsW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `tseg` reader - < valid event edge of time-stamp"]
pub type TsegR = crate::BitReader;
#[doc = "Field `tseg` writer - < valid event edge of time-stamp"]
pub type TsegW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `refen` reader - < reference clock detection function enable"]
pub type RefenR = crate::BitReader;
#[doc = "Field `refen` writer - < reference clock detection function enable"]
pub type RefenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `bpshad` reader - < shadow registers bypass control"]
pub type BpshadR = crate::BitReader;
#[doc = "Field `bpshad` writer - < shadow registers bypass control"]
pub type BpshadW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `cs` reader - < display format of clock system"]
pub type CsR = crate::BitReader;
#[doc = "Field `cs` writer - < display format of clock system"]
pub type CsW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ccen` reader - < coarse calibration function enable"]
pub type CcenR = crate::BitReader;
#[doc = "Field `ccen` writer - < coarse calibration function enable"]
pub type CcenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `alrm0en` reader - < alarm0 function enable"]
pub type Alrm0enR = crate::BitReader;
#[doc = "Field `alrm0en` writer - < alarm0 function enable"]
pub type Alrm0enW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `alrm1en` reader - < alarm1 function enable"]
pub type Alrm1enR = crate::BitReader;
#[doc = "Field `alrm1en` writer - < alarm1 function enable"]
pub type Alrm1enW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `wten` reader - < auto wakeup timer function enable"]
pub type WtenR = crate::BitReader;
#[doc = "Field `wten` writer - < auto wakeup timer function enable"]
pub type WtenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tsen` reader - < time-stamp function enable"]
pub type TsenR = crate::BitReader;
#[doc = "Field `tsen` writer - < time-stamp function enable"]
pub type TsenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `alrm0ie` reader - < RTC alarm0 interrupt enable"]
pub type Alrm0ieR = crate::BitReader;
#[doc = "Field `alrm0ie` writer - < RTC alarm0 interrupt enable"]
pub type Alrm0ieW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `alrm1ie` reader - < RTC alarm1 interrupt enable"]
pub type Alrm1ieR = crate::BitReader;
#[doc = "Field `alrm1ie` writer - < RTC alarm1 interrupt enable"]
pub type Alrm1ieW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `wtie` reader - < auto wakeup timer interrupt enable"]
pub type WtieR = crate::BitReader;
#[doc = "Field `wtie` writer - < auto wakeup timer interrupt enable"]
pub type WtieW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tsie` reader - < time-stamp interrupt enable"]
pub type TsieR = crate::BitReader;
#[doc = "Field `tsie` writer - < time-stamp interrupt enable"]
pub type TsieW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `a1h` reader - < add 1 hour(summer time change)"]
pub type A1hR = crate::BitReader;
#[doc = "Field `a1h` writer - < add 1 hour(summer time change)"]
pub type A1hW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `s1h` reader - < subtract 1 hour(winter time change)"]
pub type S1hR = crate::BitReader;
#[doc = "Field `s1h` writer - < subtract 1 hour(winter time change)"]
pub type S1hW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `dsm` reader - < daylight saving mark"]
pub type DsmR = crate::BitReader;
#[doc = "Field `dsm` writer - < daylight saving mark"]
pub type DsmW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `cos` reader - < calibration output selection"]
pub type CosR = crate::BitReader;
#[doc = "Field `cos` writer - < calibration output selection"]
pub type CosW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `opol` reader - < output polarity"]
pub type OpolR = crate::BitReader;
#[doc = "Field `opol` writer - < output polarity"]
pub type OpolW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `os` reader - < output selection"]
pub type OsR = crate::FieldReader;
#[doc = "Field `os` writer - < output selection"]
pub type OsW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `coen` reader - < calibration output enable"]
pub type CoenR = crate::BitReader;
#[doc = "Field `coen` writer - < calibration output enable"]
pub type CoenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `out2en` reader - < RTC_OUT pin select"]
pub type Out2enR = crate::BitReader;
#[doc = "Field `out2en` writer - < RTC_OUT pin select"]
pub type Out2enW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:2 - < auto wakeup timer clock selection"]
    #[inline(always)]
    pub fn wtcs(&self) -> WtcsR {
        WtcsR::new((self.bits & 7) as u8)
    }
    #[doc = "Bit 3 - < valid event edge of time-stamp"]
    #[inline(always)]
    pub fn tseg(&self) -> TsegR {
        TsegR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - < reference clock detection function enable"]
    #[inline(always)]
    pub fn refen(&self) -> RefenR {
        RefenR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - < shadow registers bypass control"]
    #[inline(always)]
    pub fn bpshad(&self) -> BpshadR {
        BpshadR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - < display format of clock system"]
    #[inline(always)]
    pub fn cs(&self) -> CsR {
        CsR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - < coarse calibration function enable"]
    #[inline(always)]
    pub fn ccen(&self) -> CcenR {
        CcenR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - < alarm0 function enable"]
    #[inline(always)]
    pub fn alrm0en(&self) -> Alrm0enR {
        Alrm0enR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - < alarm1 function enable"]
    #[inline(always)]
    pub fn alrm1en(&self) -> Alrm1enR {
        Alrm1enR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - < auto wakeup timer function enable"]
    #[inline(always)]
    pub fn wten(&self) -> WtenR {
        WtenR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - < time-stamp function enable"]
    #[inline(always)]
    pub fn tsen(&self) -> TsenR {
        TsenR::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - < RTC alarm0 interrupt enable"]
    #[inline(always)]
    pub fn alrm0ie(&self) -> Alrm0ieR {
        Alrm0ieR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - < RTC alarm1 interrupt enable"]
    #[inline(always)]
    pub fn alrm1ie(&self) -> Alrm1ieR {
        Alrm1ieR::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - < auto wakeup timer interrupt enable"]
    #[inline(always)]
    pub fn wtie(&self) -> WtieR {
        WtieR::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - < time-stamp interrupt enable"]
    #[inline(always)]
    pub fn tsie(&self) -> TsieR {
        TsieR::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - < add 1 hour(summer time change)"]
    #[inline(always)]
    pub fn a1h(&self) -> A1hR {
        A1hR::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - < subtract 1 hour(winter time change)"]
    #[inline(always)]
    pub fn s1h(&self) -> S1hR {
        S1hR::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - < daylight saving mark"]
    #[inline(always)]
    pub fn dsm(&self) -> DsmR {
        DsmR::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - < calibration output selection"]
    #[inline(always)]
    pub fn cos(&self) -> CosR {
        CosR::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - < output polarity"]
    #[inline(always)]
    pub fn opol(&self) -> OpolR {
        OpolR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bits 21:22 - < output selection"]
    #[inline(always)]
    pub fn os(&self) -> OsR {
        OsR::new(((self.bits >> 21) & 3) as u8)
    }
    #[doc = "Bit 23 - < calibration output enable"]
    #[inline(always)]
    pub fn coen(&self) -> CoenR {
        CoenR::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 31 - < RTC_OUT pin select"]
    #[inline(always)]
    pub fn out2en(&self) -> Out2enR {
        Out2enR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:2 - < auto wakeup timer clock selection"]
    #[inline(always)]
    pub fn wtcs(&mut self) -> WtcsW<'_, CtlSpec> {
        WtcsW::new(self, 0)
    }
    #[doc = "Bit 3 - < valid event edge of time-stamp"]
    #[inline(always)]
    pub fn tseg(&mut self) -> TsegW<'_, CtlSpec> {
        TsegW::new(self, 3)
    }
    #[doc = "Bit 4 - < reference clock detection function enable"]
    #[inline(always)]
    pub fn refen(&mut self) -> RefenW<'_, CtlSpec> {
        RefenW::new(self, 4)
    }
    #[doc = "Bit 5 - < shadow registers bypass control"]
    #[inline(always)]
    pub fn bpshad(&mut self) -> BpshadW<'_, CtlSpec> {
        BpshadW::new(self, 5)
    }
    #[doc = "Bit 6 - < display format of clock system"]
    #[inline(always)]
    pub fn cs(&mut self) -> CsW<'_, CtlSpec> {
        CsW::new(self, 6)
    }
    #[doc = "Bit 7 - < coarse calibration function enable"]
    #[inline(always)]
    pub fn ccen(&mut self) -> CcenW<'_, CtlSpec> {
        CcenW::new(self, 7)
    }
    #[doc = "Bit 8 - < alarm0 function enable"]
    #[inline(always)]
    pub fn alrm0en(&mut self) -> Alrm0enW<'_, CtlSpec> {
        Alrm0enW::new(self, 8)
    }
    #[doc = "Bit 9 - < alarm1 function enable"]
    #[inline(always)]
    pub fn alrm1en(&mut self) -> Alrm1enW<'_, CtlSpec> {
        Alrm1enW::new(self, 9)
    }
    #[doc = "Bit 10 - < auto wakeup timer function enable"]
    #[inline(always)]
    pub fn wten(&mut self) -> WtenW<'_, CtlSpec> {
        WtenW::new(self, 10)
    }
    #[doc = "Bit 11 - < time-stamp function enable"]
    #[inline(always)]
    pub fn tsen(&mut self) -> TsenW<'_, CtlSpec> {
        TsenW::new(self, 11)
    }
    #[doc = "Bit 12 - < RTC alarm0 interrupt enable"]
    #[inline(always)]
    pub fn alrm0ie(&mut self) -> Alrm0ieW<'_, CtlSpec> {
        Alrm0ieW::new(self, 12)
    }
    #[doc = "Bit 13 - < RTC alarm1 interrupt enable"]
    #[inline(always)]
    pub fn alrm1ie(&mut self) -> Alrm1ieW<'_, CtlSpec> {
        Alrm1ieW::new(self, 13)
    }
    #[doc = "Bit 14 - < auto wakeup timer interrupt enable"]
    #[inline(always)]
    pub fn wtie(&mut self) -> WtieW<'_, CtlSpec> {
        WtieW::new(self, 14)
    }
    #[doc = "Bit 15 - < time-stamp interrupt enable"]
    #[inline(always)]
    pub fn tsie(&mut self) -> TsieW<'_, CtlSpec> {
        TsieW::new(self, 15)
    }
    #[doc = "Bit 16 - < add 1 hour(summer time change)"]
    #[inline(always)]
    pub fn a1h(&mut self) -> A1hW<'_, CtlSpec> {
        A1hW::new(self, 16)
    }
    #[doc = "Bit 17 - < subtract 1 hour(winter time change)"]
    #[inline(always)]
    pub fn s1h(&mut self) -> S1hW<'_, CtlSpec> {
        S1hW::new(self, 17)
    }
    #[doc = "Bit 18 - < daylight saving mark"]
    #[inline(always)]
    pub fn dsm(&mut self) -> DsmW<'_, CtlSpec> {
        DsmW::new(self, 18)
    }
    #[doc = "Bit 19 - < calibration output selection"]
    #[inline(always)]
    pub fn cos(&mut self) -> CosW<'_, CtlSpec> {
        CosW::new(self, 19)
    }
    #[doc = "Bit 20 - < output polarity"]
    #[inline(always)]
    pub fn opol(&mut self) -> OpolW<'_, CtlSpec> {
        OpolW::new(self, 20)
    }
    #[doc = "Bits 21:22 - < output selection"]
    #[inline(always)]
    pub fn os(&mut self) -> OsW<'_, CtlSpec> {
        OsW::new(self, 21)
    }
    #[doc = "Bit 23 - < calibration output enable"]
    #[inline(always)]
    pub fn coen(&mut self) -> CoenW<'_, CtlSpec> {
        CoenW::new(self, 23)
    }
    #[doc = "Bit 31 - < RTC_OUT pin select"]
    #[inline(always)]
    pub fn out2en(&mut self) -> Out2enW<'_, CtlSpec> {
        Out2enW::new(self, 31)
    }
}
#[doc = "< RTC control register\n\nYou can [`read`](crate::Reg::read) this register and get [`ctl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CtlSpec;
impl crate::RegisterSpec for CtlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ctl::R`](R) reader structure"]
impl crate::Readable for CtlSpec {}
#[doc = "`write(|w| ..)` method takes [`ctl::W`](W) writer structure"]
impl crate::Writable for CtlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ctl to value 0"]
impl crate::Resettable for CtlSpec {}
