#[doc = "Register `stat` reader"]
pub type R = crate::R<StatSpec>;
#[doc = "Register `stat` writer"]
pub type W = crate::W<StatSpec>;
#[doc = "Field `alrm0wf` reader - < alarm0 configuration can be write flag"]
pub type Alrm0wfR = crate::BitReader;
#[doc = "Field `alrm0wf` writer - < alarm0 configuration can be write flag"]
pub type Alrm0wfW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `alrm1wf` reader - < alarm1 configuration can be write flag"]
pub type Alrm1wfR = crate::BitReader;
#[doc = "Field `alrm1wf` writer - < alarm1 configuration can be write flag"]
pub type Alrm1wfW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `wtwf` reader - < wakeup timer can be write flag"]
pub type WtwfR = crate::BitReader;
#[doc = "Field `wtwf` writer - < wakeup timer can be write flag"]
pub type WtwfW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `sopf` reader - < shift function operation pending flag"]
pub type SopfR = crate::BitReader;
#[doc = "Field `sopf` writer - < shift function operation pending flag"]
pub type SopfW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ycm` reader - < year configuration mark status flag"]
pub type YcmR = crate::BitReader;
#[doc = "Field `ycm` writer - < year configuration mark status flag"]
pub type YcmW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `rsynf` reader - < register synchronization flag"]
pub type RsynfR = crate::BitReader;
#[doc = "Field `rsynf` writer - < register synchronization flag"]
pub type RsynfW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `initf` reader - < initialization state flag"]
pub type InitfR = crate::BitReader;
#[doc = "Field `initf` writer - < initialization state flag"]
pub type InitfW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `initm` reader - < enter initialization mode"]
pub type InitmR = crate::BitReader;
#[doc = "Field `initm` writer - < enter initialization mode"]
pub type InitmW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `alrm0f` reader - < alarm0 occurs flag"]
pub type Alrm0fR = crate::BitReader;
#[doc = "Field `alrm0f` writer - < alarm0 occurs flag"]
pub type Alrm0fW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `alrm1f` reader - < alarm1 occurs flag"]
pub type Alrm1fR = crate::BitReader;
#[doc = "Field `alrm1f` writer - < alarm1 occurs flag"]
pub type Alrm1fW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `wtf` reader - < wakeup timer occurs flag"]
pub type WtfR = crate::BitReader;
#[doc = "Field `wtf` writer - < wakeup timer occurs flag"]
pub type WtfW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tsf` reader - < time-stamp flag"]
pub type TsfR = crate::BitReader;
#[doc = "Field `tsf` writer - < time-stamp flag"]
pub type TsfW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tsovrf` reader - < time-stamp overflow flag"]
pub type TsovrfR = crate::BitReader;
#[doc = "Field `tsovrf` writer - < time-stamp overflow flag"]
pub type TsovrfW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tp0f` reader - < RTC tamper 0 detected flag"]
pub type Tp0fR = crate::BitReader;
#[doc = "Field `tp0f` writer - < RTC tamper 0 detected flag"]
pub type Tp0fW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tp1f` reader - < RTC tamper 1 detected flag"]
pub type Tp1fR = crate::BitReader;
#[doc = "Field `tp1f` writer - < RTC tamper 1 detected flag"]
pub type Tp1fW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `scpf` reader - < smooth calibration pending flag"]
pub type ScpfR = crate::BitReader;
#[doc = "Field `scpf` writer - < smooth calibration pending flag"]
pub type ScpfW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - < alarm0 configuration can be write flag"]
    #[inline(always)]
    pub fn alrm0wf(&self) -> Alrm0wfR {
        Alrm0wfR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - < alarm1 configuration can be write flag"]
    #[inline(always)]
    pub fn alrm1wf(&self) -> Alrm1wfR {
        Alrm1wfR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - < wakeup timer can be write flag"]
    #[inline(always)]
    pub fn wtwf(&self) -> WtwfR {
        WtwfR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - < shift function operation pending flag"]
    #[inline(always)]
    pub fn sopf(&self) -> SopfR {
        SopfR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - < year configuration mark status flag"]
    #[inline(always)]
    pub fn ycm(&self) -> YcmR {
        YcmR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - < register synchronization flag"]
    #[inline(always)]
    pub fn rsynf(&self) -> RsynfR {
        RsynfR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - < initialization state flag"]
    #[inline(always)]
    pub fn initf(&self) -> InitfR {
        InitfR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - < enter initialization mode"]
    #[inline(always)]
    pub fn initm(&self) -> InitmR {
        InitmR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - < alarm0 occurs flag"]
    #[inline(always)]
    pub fn alrm0f(&self) -> Alrm0fR {
        Alrm0fR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - < alarm1 occurs flag"]
    #[inline(always)]
    pub fn alrm1f(&self) -> Alrm1fR {
        Alrm1fR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - < wakeup timer occurs flag"]
    #[inline(always)]
    pub fn wtf(&self) -> WtfR {
        WtfR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - < time-stamp flag"]
    #[inline(always)]
    pub fn tsf(&self) -> TsfR {
        TsfR::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - < time-stamp overflow flag"]
    #[inline(always)]
    pub fn tsovrf(&self) -> TsovrfR {
        TsovrfR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - < RTC tamper 0 detected flag"]
    #[inline(always)]
    pub fn tp0f(&self) -> Tp0fR {
        Tp0fR::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - < RTC tamper 1 detected flag"]
    #[inline(always)]
    pub fn tp1f(&self) -> Tp1fR {
        Tp1fR::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 16 - < smooth calibration pending flag"]
    #[inline(always)]
    pub fn scpf(&self) -> ScpfR {
        ScpfR::new(((self.bits >> 16) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - < alarm0 configuration can be write flag"]
    #[inline(always)]
    pub fn alrm0wf(&mut self) -> Alrm0wfW<'_, StatSpec> {
        Alrm0wfW::new(self, 0)
    }
    #[doc = "Bit 1 - < alarm1 configuration can be write flag"]
    #[inline(always)]
    pub fn alrm1wf(&mut self) -> Alrm1wfW<'_, StatSpec> {
        Alrm1wfW::new(self, 1)
    }
    #[doc = "Bit 2 - < wakeup timer can be write flag"]
    #[inline(always)]
    pub fn wtwf(&mut self) -> WtwfW<'_, StatSpec> {
        WtwfW::new(self, 2)
    }
    #[doc = "Bit 3 - < shift function operation pending flag"]
    #[inline(always)]
    pub fn sopf(&mut self) -> SopfW<'_, StatSpec> {
        SopfW::new(self, 3)
    }
    #[doc = "Bit 4 - < year configuration mark status flag"]
    #[inline(always)]
    pub fn ycm(&mut self) -> YcmW<'_, StatSpec> {
        YcmW::new(self, 4)
    }
    #[doc = "Bit 5 - < register synchronization flag"]
    #[inline(always)]
    pub fn rsynf(&mut self) -> RsynfW<'_, StatSpec> {
        RsynfW::new(self, 5)
    }
    #[doc = "Bit 6 - < initialization state flag"]
    #[inline(always)]
    pub fn initf(&mut self) -> InitfW<'_, StatSpec> {
        InitfW::new(self, 6)
    }
    #[doc = "Bit 7 - < enter initialization mode"]
    #[inline(always)]
    pub fn initm(&mut self) -> InitmW<'_, StatSpec> {
        InitmW::new(self, 7)
    }
    #[doc = "Bit 8 - < alarm0 occurs flag"]
    #[inline(always)]
    pub fn alrm0f(&mut self) -> Alrm0fW<'_, StatSpec> {
        Alrm0fW::new(self, 8)
    }
    #[doc = "Bit 9 - < alarm1 occurs flag"]
    #[inline(always)]
    pub fn alrm1f(&mut self) -> Alrm1fW<'_, StatSpec> {
        Alrm1fW::new(self, 9)
    }
    #[doc = "Bit 10 - < wakeup timer occurs flag"]
    #[inline(always)]
    pub fn wtf(&mut self) -> WtfW<'_, StatSpec> {
        WtfW::new(self, 10)
    }
    #[doc = "Bit 11 - < time-stamp flag"]
    #[inline(always)]
    pub fn tsf(&mut self) -> TsfW<'_, StatSpec> {
        TsfW::new(self, 11)
    }
    #[doc = "Bit 12 - < time-stamp overflow flag"]
    #[inline(always)]
    pub fn tsovrf(&mut self) -> TsovrfW<'_, StatSpec> {
        TsovrfW::new(self, 12)
    }
    #[doc = "Bit 13 - < RTC tamper 0 detected flag"]
    #[inline(always)]
    pub fn tp0f(&mut self) -> Tp0fW<'_, StatSpec> {
        Tp0fW::new(self, 13)
    }
    #[doc = "Bit 14 - < RTC tamper 1 detected flag"]
    #[inline(always)]
    pub fn tp1f(&mut self) -> Tp1fW<'_, StatSpec> {
        Tp1fW::new(self, 14)
    }
    #[doc = "Bit 16 - < smooth calibration pending flag"]
    #[inline(always)]
    pub fn scpf(&mut self) -> ScpfW<'_, StatSpec> {
        ScpfW::new(self, 16)
    }
}
#[doc = "< RTC status register\n\nYou can [`read`](crate::Reg::read) this register and get [`stat::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`stat::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct StatSpec;
impl crate::RegisterSpec for StatSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`stat::R`](R) reader structure"]
impl crate::Readable for StatSpec {}
#[doc = "`write(|w| ..)` method takes [`stat::W`](W) writer structure"]
impl crate::Writable for StatSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets stat to value 0"]
impl crate::Resettable for StatSpec {}
