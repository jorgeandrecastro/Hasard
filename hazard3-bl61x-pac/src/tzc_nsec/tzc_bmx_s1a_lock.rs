#[doc = "Register `tzc_bmx_s1a_lock` reader"]
pub type R = crate::R<TzcBmxS1aLockSpec>;
#[doc = "Register `tzc_bmx_s1a_lock` writer"]
pub type W = crate::W<TzcBmxS1aLockSpec>;
#[doc = "Field `tzc_bmx_s1a0_tzsid_lock` reader - "]
pub type TzcBmxS1a0TzsidLockR = crate::BitReader;
#[doc = "Field `tzc_bmx_s1a1_tzsid_lock` reader - "]
pub type TzcBmxS1a1TzsidLockR = crate::BitReader;
#[doc = "Field `tzc_bmx_s1a2_tzsid_lock` reader - "]
pub type TzcBmxS1a2TzsidLockR = crate::BitReader;
#[doc = "Field `tzc_bmx_s1a3_tzsid_lock` reader - "]
pub type TzcBmxS1a3TzsidLockR = crate::BitReader;
#[doc = "Field `tzc_bmx_s1a4_tzsid_lock` reader - "]
pub type TzcBmxS1a4TzsidLockR = crate::BitReader;
#[doc = "Field `tzc_bmx_s1a5_tzsid_lock` reader - "]
pub type TzcBmxS1a5TzsidLockR = crate::BitReader;
#[doc = "Field `tzc_bmx_s1a6_tzsid_lock` reader - "]
pub type TzcBmxS1a6TzsidLockR = crate::BitReader;
#[doc = "Field `tzc_bmx_s1a7_tzsid_lock` reader - "]
pub type TzcBmxS1a7TzsidLockR = crate::BitReader;
#[doc = "Field `tzc_bmx_s1a8_tzsid_lock` reader - "]
pub type TzcBmxS1a8TzsidLockR = crate::BitReader;
#[doc = "Field `tzc_bmx_s1a9_tzsid_lock` reader - "]
pub type TzcBmxS1a9TzsidLockR = crate::BitReader;
#[doc = "Field `tzc_bmx_s1aa_tzsid_lock` reader - "]
pub type TzcBmxS1aaTzsidLockR = crate::BitReader;
#[doc = "Field `tzc_bmx_s1ab_tzsid_lock` reader - "]
pub type TzcBmxS1abTzsidLockR = crate::BitReader;
#[doc = "Field `tzc_bmx_s1ac_tzsid_lock` reader - "]
pub type TzcBmxS1acTzsidLockR = crate::BitReader;
#[doc = "Field `tzc_bmx_s1ad_tzsid_lock` reader - "]
pub type TzcBmxS1adTzsidLockR = crate::BitReader;
#[doc = "Field `tzc_bmx_s1ae_tzsid_lock` reader - "]
pub type TzcBmxS1aeTzsidLockR = crate::BitReader;
#[doc = "Field `tzc_bmx_s1af_tzsid_lock` reader - "]
pub type TzcBmxS1afTzsidLockR = crate::BitReader;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn tzc_bmx_s1a0_tzsid_lock(&self) -> TzcBmxS1a0TzsidLockR {
        TzcBmxS1a0TzsidLockR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn tzc_bmx_s1a1_tzsid_lock(&self) -> TzcBmxS1a1TzsidLockR {
        TzcBmxS1a1TzsidLockR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn tzc_bmx_s1a2_tzsid_lock(&self) -> TzcBmxS1a2TzsidLockR {
        TzcBmxS1a2TzsidLockR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn tzc_bmx_s1a3_tzsid_lock(&self) -> TzcBmxS1a3TzsidLockR {
        TzcBmxS1a3TzsidLockR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn tzc_bmx_s1a4_tzsid_lock(&self) -> TzcBmxS1a4TzsidLockR {
        TzcBmxS1a4TzsidLockR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn tzc_bmx_s1a5_tzsid_lock(&self) -> TzcBmxS1a5TzsidLockR {
        TzcBmxS1a5TzsidLockR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn tzc_bmx_s1a6_tzsid_lock(&self) -> TzcBmxS1a6TzsidLockR {
        TzcBmxS1a6TzsidLockR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn tzc_bmx_s1a7_tzsid_lock(&self) -> TzcBmxS1a7TzsidLockR {
        TzcBmxS1a7TzsidLockR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn tzc_bmx_s1a8_tzsid_lock(&self) -> TzcBmxS1a8TzsidLockR {
        TzcBmxS1a8TzsidLockR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn tzc_bmx_s1a9_tzsid_lock(&self) -> TzcBmxS1a9TzsidLockR {
        TzcBmxS1a9TzsidLockR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn tzc_bmx_s1aa_tzsid_lock(&self) -> TzcBmxS1aaTzsidLockR {
        TzcBmxS1aaTzsidLockR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn tzc_bmx_s1ab_tzsid_lock(&self) -> TzcBmxS1abTzsidLockR {
        TzcBmxS1abTzsidLockR::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn tzc_bmx_s1ac_tzsid_lock(&self) -> TzcBmxS1acTzsidLockR {
        TzcBmxS1acTzsidLockR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn tzc_bmx_s1ad_tzsid_lock(&self) -> TzcBmxS1adTzsidLockR {
        TzcBmxS1adTzsidLockR::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14"]
    #[inline(always)]
    pub fn tzc_bmx_s1ae_tzsid_lock(&self) -> TzcBmxS1aeTzsidLockR {
        TzcBmxS1aeTzsidLockR::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn tzc_bmx_s1af_tzsid_lock(&self) -> TzcBmxS1afTzsidLockR {
        TzcBmxS1afTzsidLockR::new(((self.bits >> 15) & 1) != 0)
    }
}
impl W {}
#[doc = "tzc_bmx_s1a_lock register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_bmx_s1a_lock::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_bmx_s1a_lock::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TzcBmxS1aLockSpec;
impl crate::RegisterSpec for TzcBmxS1aLockSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`tzc_bmx_s1a_lock::R`](R) reader structure"]
impl crate::Readable for TzcBmxS1aLockSpec {}
#[doc = "`write(|w| ..)` method takes [`tzc_bmx_s1a_lock::W`](W) writer structure"]
impl crate::Writable for TzcBmxS1aLockSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets tzc_bmx_s1a_lock to value 0"]
impl crate::Resettable for TzcBmxS1aLockSpec {}
