#[doc = "Register `alrm0td` reader"]
pub type R = crate::R<Alrm0tdSpec>;
#[doc = "Register `alrm0td` writer"]
pub type W = crate::W<Alrm0tdSpec>;
#[doc = "Field `scu` reader - < second units in BCD code"]
pub type ScuR = crate::FieldReader;
#[doc = "Field `scu` writer - < second units in BCD code"]
pub type ScuW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `sct` reader - < second tens in BCD code"]
pub type SctR = crate::FieldReader;
#[doc = "Field `sct` writer - < second tens in BCD code"]
pub type SctW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `msks` reader - < alarm second mask bit"]
pub type MsksR = crate::BitReader;
#[doc = "Field `msks` writer - < alarm second mask bit"]
pub type MsksW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `mnu` reader - < minutes units in BCD code"]
pub type MnuR = crate::FieldReader;
#[doc = "Field `mnu` writer - < minutes units in BCD code"]
pub type MnuW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `mnt` reader - < minutes tens in BCD code"]
pub type MntR = crate::FieldReader;
#[doc = "Field `mnt` writer - < minutes tens in BCD code"]
pub type MntW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `mskm` reader - < alarm minutes mask bit"]
pub type MskmR = crate::BitReader;
#[doc = "Field `mskm` writer - < alarm minutes mask bit"]
pub type MskmW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `hru` reader - < hour units in BCD code"]
pub type HruR = crate::FieldReader;
#[doc = "Field `hru` writer - < hour units in BCD code"]
pub type HruW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `hrt` reader - < hour tens in BCD code"]
pub type HrtR = crate::FieldReader;
#[doc = "Field `hrt` writer - < hour tens in BCD code"]
pub type HrtW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `pm` reader - < AM/PM flag"]
pub type PmR = crate::BitReader;
#[doc = "Field `pm` writer - < AM/PM flag"]
pub type PmW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `mskh` reader - < alarm hour mask bit"]
pub type MskhR = crate::BitReader;
#[doc = "Field `mskh` writer - < alarm hour mask bit"]
pub type MskhW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `dayu` reader - < date units or week day in BCD code"]
pub type DayuR = crate::FieldReader;
#[doc = "Field `dayu` writer - < date units or week day in BCD code"]
pub type DayuW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `dayt` reader - < date tens in BCD code"]
pub type DaytR = crate::FieldReader;
#[doc = "Field `dayt` writer - < date tens in BCD code"]
pub type DaytW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `dows` reader - < day of week selection"]
pub type DowsR = crate::BitReader;
#[doc = "Field `dows` writer - < day of week selection"]
pub type DowsW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `mskd` reader - < alarm date mask bit"]
pub type MskdR = crate::BitReader;
#[doc = "Field `mskd` writer - < alarm date mask bit"]
pub type MskdW<'a, REG> = crate::BitWriter<'a, REG>;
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
    #[doc = "Bit 7 - < alarm second mask bit"]
    #[inline(always)]
    pub fn msks(&self) -> MsksR {
        MsksR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bits 8:11 - < minutes units in BCD code"]
    #[inline(always)]
    pub fn mnu(&self) -> MnuR {
        MnuR::new(((self.bits >> 8) & 0x0f) as u8)
    }
    #[doc = "Bits 12:14 - < minutes tens in BCD code"]
    #[inline(always)]
    pub fn mnt(&self) -> MntR {
        MntR::new(((self.bits >> 12) & 7) as u8)
    }
    #[doc = "Bit 15 - < alarm minutes mask bit"]
    #[inline(always)]
    pub fn mskm(&self) -> MskmR {
        MskmR::new(((self.bits >> 15) & 1) != 0)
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
    #[doc = "Bit 22 - < AM/PM flag"]
    #[inline(always)]
    pub fn pm(&self) -> PmR {
        PmR::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - < alarm hour mask bit"]
    #[inline(always)]
    pub fn mskh(&self) -> MskhR {
        MskhR::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bits 24:27 - < date units or week day in BCD code"]
    #[inline(always)]
    pub fn dayu(&self) -> DayuR {
        DayuR::new(((self.bits >> 24) & 0x0f) as u8)
    }
    #[doc = "Bits 28:29 - < date tens in BCD code"]
    #[inline(always)]
    pub fn dayt(&self) -> DaytR {
        DaytR::new(((self.bits >> 28) & 3) as u8)
    }
    #[doc = "Bit 30 - < day of week selection"]
    #[inline(always)]
    pub fn dows(&self) -> DowsR {
        DowsR::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - < alarm date mask bit"]
    #[inline(always)]
    pub fn mskd(&self) -> MskdR {
        MskdR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:3 - < second units in BCD code"]
    #[inline(always)]
    pub fn scu(&mut self) -> ScuW<'_, Alrm0tdSpec> {
        ScuW::new(self, 0)
    }
    #[doc = "Bits 4:6 - < second tens in BCD code"]
    #[inline(always)]
    pub fn sct(&mut self) -> SctW<'_, Alrm0tdSpec> {
        SctW::new(self, 4)
    }
    #[doc = "Bit 7 - < alarm second mask bit"]
    #[inline(always)]
    pub fn msks(&mut self) -> MsksW<'_, Alrm0tdSpec> {
        MsksW::new(self, 7)
    }
    #[doc = "Bits 8:11 - < minutes units in BCD code"]
    #[inline(always)]
    pub fn mnu(&mut self) -> MnuW<'_, Alrm0tdSpec> {
        MnuW::new(self, 8)
    }
    #[doc = "Bits 12:14 - < minutes tens in BCD code"]
    #[inline(always)]
    pub fn mnt(&mut self) -> MntW<'_, Alrm0tdSpec> {
        MntW::new(self, 12)
    }
    #[doc = "Bit 15 - < alarm minutes mask bit"]
    #[inline(always)]
    pub fn mskm(&mut self) -> MskmW<'_, Alrm0tdSpec> {
        MskmW::new(self, 15)
    }
    #[doc = "Bits 16:19 - < hour units in BCD code"]
    #[inline(always)]
    pub fn hru(&mut self) -> HruW<'_, Alrm0tdSpec> {
        HruW::new(self, 16)
    }
    #[doc = "Bits 20:21 - < hour tens in BCD code"]
    #[inline(always)]
    pub fn hrt(&mut self) -> HrtW<'_, Alrm0tdSpec> {
        HrtW::new(self, 20)
    }
    #[doc = "Bit 22 - < AM/PM flag"]
    #[inline(always)]
    pub fn pm(&mut self) -> PmW<'_, Alrm0tdSpec> {
        PmW::new(self, 22)
    }
    #[doc = "Bit 23 - < alarm hour mask bit"]
    #[inline(always)]
    pub fn mskh(&mut self) -> MskhW<'_, Alrm0tdSpec> {
        MskhW::new(self, 23)
    }
    #[doc = "Bits 24:27 - < date units or week day in BCD code"]
    #[inline(always)]
    pub fn dayu(&mut self) -> DayuW<'_, Alrm0tdSpec> {
        DayuW::new(self, 24)
    }
    #[doc = "Bits 28:29 - < date tens in BCD code"]
    #[inline(always)]
    pub fn dayt(&mut self) -> DaytW<'_, Alrm0tdSpec> {
        DaytW::new(self, 28)
    }
    #[doc = "Bit 30 - < day of week selection"]
    #[inline(always)]
    pub fn dows(&mut self) -> DowsW<'_, Alrm0tdSpec> {
        DowsW::new(self, 30)
    }
    #[doc = "Bit 31 - < alarm date mask bit"]
    #[inline(always)]
    pub fn mskd(&mut self) -> MskdW<'_, Alrm0tdSpec> {
        MskdW::new(self, 31)
    }
}
#[doc = "< RTC alarm 0 time and date register\n\nYou can [`read`](crate::Reg::read) this register and get [`alrm0td::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`alrm0td::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Alrm0tdSpec;
impl crate::RegisterSpec for Alrm0tdSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`alrm0td::R`](R) reader structure"]
impl crate::Readable for Alrm0tdSpec {}
#[doc = "`write(|w| ..)` method takes [`alrm0td::W`](W) writer structure"]
impl crate::Writable for Alrm0tdSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets alrm0td to value 0"]
impl crate::Resettable for Alrm0tdSpec {}
