#[doc = "Register `swevg` reader"]
pub type R = crate::R<SwevgSpec>;
#[doc = "Register `swevg` writer"]
pub type W = crate::W<SwevgSpec>;
#[doc = "Field `upg` reader - < update event generate"]
pub type UpgR = crate::BitReader;
#[doc = "Field `upg` writer - < update event generate"]
pub type UpgW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ch0g` reader - < channel 0 capture or compare event generation"]
pub type Ch0gR = crate::BitReader;
#[doc = "Field `ch0g` writer - < channel 0 capture or compare event generation"]
pub type Ch0gW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ch1g` reader - < channel 1 capture or compare event generation"]
pub type Ch1gR = crate::BitReader;
#[doc = "Field `ch1g` writer - < channel 1 capture or compare event generation"]
pub type Ch1gW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ch2g` reader - < channel 2 capture or compare event generation"]
pub type Ch2gR = crate::BitReader;
#[doc = "Field `ch2g` writer - < channel 2 capture or compare event generation"]
pub type Ch2gW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ch3g` reader - < channel 3 capture or compare event generation"]
pub type Ch3gR = crate::BitReader;
#[doc = "Field `ch3g` writer - < channel 3 capture or compare event generation"]
pub type Ch3gW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `cmtg` reader - < channel commutation event generation"]
pub type CmtgR = crate::BitReader;
#[doc = "Field `cmtg` writer - < channel commutation event generation"]
pub type CmtgW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `trgg` reader - < trigger event generation"]
pub type TrggR = crate::BitReader;
#[doc = "Field `trgg` writer - < trigger event generation"]
pub type TrggW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `brkg` reader - < break event generation"]
pub type BrkgR = crate::BitReader;
#[doc = "Field `brkg` writer - < break event generation"]
pub type BrkgW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - < update event generate"]
    #[inline(always)]
    pub fn upg(&self) -> UpgR {
        UpgR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - < channel 0 capture or compare event generation"]
    #[inline(always)]
    pub fn ch0g(&self) -> Ch0gR {
        Ch0gR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - < channel 1 capture or compare event generation"]
    #[inline(always)]
    pub fn ch1g(&self) -> Ch1gR {
        Ch1gR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - < channel 2 capture or compare event generation"]
    #[inline(always)]
    pub fn ch2g(&self) -> Ch2gR {
        Ch2gR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - < channel 3 capture or compare event generation"]
    #[inline(always)]
    pub fn ch3g(&self) -> Ch3gR {
        Ch3gR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - < channel commutation event generation"]
    #[inline(always)]
    pub fn cmtg(&self) -> CmtgR {
        CmtgR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - < trigger event generation"]
    #[inline(always)]
    pub fn trgg(&self) -> TrggR {
        TrggR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - < break event generation"]
    #[inline(always)]
    pub fn brkg(&self) -> BrkgR {
        BrkgR::new(((self.bits >> 7) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - < update event generate"]
    #[inline(always)]
    pub fn upg(&mut self) -> UpgW<'_, SwevgSpec> {
        UpgW::new(self, 0)
    }
    #[doc = "Bit 1 - < channel 0 capture or compare event generation"]
    #[inline(always)]
    pub fn ch0g(&mut self) -> Ch0gW<'_, SwevgSpec> {
        Ch0gW::new(self, 1)
    }
    #[doc = "Bit 2 - < channel 1 capture or compare event generation"]
    #[inline(always)]
    pub fn ch1g(&mut self) -> Ch1gW<'_, SwevgSpec> {
        Ch1gW::new(self, 2)
    }
    #[doc = "Bit 3 - < channel 2 capture or compare event generation"]
    #[inline(always)]
    pub fn ch2g(&mut self) -> Ch2gW<'_, SwevgSpec> {
        Ch2gW::new(self, 3)
    }
    #[doc = "Bit 4 - < channel 3 capture or compare event generation"]
    #[inline(always)]
    pub fn ch3g(&mut self) -> Ch3gW<'_, SwevgSpec> {
        Ch3gW::new(self, 4)
    }
    #[doc = "Bit 5 - < channel commutation event generation"]
    #[inline(always)]
    pub fn cmtg(&mut self) -> CmtgW<'_, SwevgSpec> {
        CmtgW::new(self, 5)
    }
    #[doc = "Bit 6 - < trigger event generation"]
    #[inline(always)]
    pub fn trgg(&mut self) -> TrggW<'_, SwevgSpec> {
        TrggW::new(self, 6)
    }
    #[doc = "Bit 7 - < break event generation"]
    #[inline(always)]
    pub fn brkg(&mut self) -> BrkgW<'_, SwevgSpec> {
        BrkgW::new(self, 7)
    }
}
#[doc = "< TIMER software event generation register\n\nYou can [`read`](crate::Reg::read) this register and get [`swevg::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`swevg::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SwevgSpec;
impl crate::RegisterSpec for SwevgSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`swevg::R`](R) reader structure"]
impl crate::Readable for SwevgSpec {}
#[doc = "`write(|w| ..)` method takes [`swevg::W`](W) writer structure"]
impl crate::Writable for SwevgSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets swevg to value 0"]
impl crate::Resettable for SwevgSpec {}
