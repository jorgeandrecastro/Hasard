#[doc = "Register `tzc_bmx_s1` reader"]
pub type R = crate::R<TzcBmxS1Spec>;
#[doc = "Register `tzc_bmx_s1` writer"]
pub type W = crate::W<TzcBmxS1Spec>;
#[doc = "Field `tzc_bmx_s10_tzsid_en` reader - "]
pub type TzcBmxS10TzsidEnR = crate::FieldReader;
#[doc = "Field `tzc_bmx_s11_tzsid_en` reader - "]
pub type TzcBmxS11TzsidEnR = crate::FieldReader;
#[doc = "Field `tzc_bmx_s12_tzsid_en` reader - "]
pub type TzcBmxS12TzsidEnR = crate::FieldReader;
#[doc = "Field `tzc_bmx_s13_tzsid_en` reader - "]
pub type TzcBmxS13TzsidEnR = crate::FieldReader;
#[doc = "Field `tzc_bmx_s14_tzsid_en` reader - "]
pub type TzcBmxS14TzsidEnR = crate::FieldReader;
#[doc = "Field `tzc_bmx_s15_tzsid_en` reader - "]
pub type TzcBmxS15TzsidEnR = crate::FieldReader;
#[doc = "Field `tzc_bmx_s16_tzsid_en` reader - "]
pub type TzcBmxS16TzsidEnR = crate::FieldReader;
#[doc = "Field `tzc_bmx_s17_tzsid_en` reader - "]
pub type TzcBmxS17TzsidEnR = crate::FieldReader;
#[doc = "Field `tzc_bmx_s18_tzsid_en` reader - "]
pub type TzcBmxS18TzsidEnR = crate::FieldReader;
#[doc = "Field `tzc_bmx_s19_tzsid_en` reader - "]
pub type TzcBmxS19TzsidEnR = crate::FieldReader;
#[doc = "Field `tzc_bmx_s1a_tzsid_en` reader - "]
pub type TzcBmxS1aTzsidEnR = crate::FieldReader;
#[doc = "Field `tzc_bmx_s1b_tzsid_en` reader - "]
pub type TzcBmxS1bTzsidEnR = crate::FieldReader;
#[doc = "Field `tzc_bmx_s1c_tzsid_en` reader - "]
pub type TzcBmxS1cTzsidEnR = crate::FieldReader;
#[doc = "Field `tzc_bmx_s1d_tzsid_en` reader - "]
pub type TzcBmxS1dTzsidEnR = crate::FieldReader;
#[doc = "Field `tzc_bmx_s1e_tzsid_en` reader - "]
pub type TzcBmxS1eTzsidEnR = crate::FieldReader;
#[doc = "Field `tzc_bmx_s1f_tzsid_en` reader - "]
pub type TzcBmxS1fTzsidEnR = crate::FieldReader;
impl R {
    #[doc = "Bits 0:1"]
    #[inline(always)]
    pub fn tzc_bmx_s10_tzsid_en(&self) -> TzcBmxS10TzsidEnR {
        TzcBmxS10TzsidEnR::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn tzc_bmx_s11_tzsid_en(&self) -> TzcBmxS11TzsidEnR {
        TzcBmxS11TzsidEnR::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bits 4:5"]
    #[inline(always)]
    pub fn tzc_bmx_s12_tzsid_en(&self) -> TzcBmxS12TzsidEnR {
        TzcBmxS12TzsidEnR::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bits 6:7"]
    #[inline(always)]
    pub fn tzc_bmx_s13_tzsid_en(&self) -> TzcBmxS13TzsidEnR {
        TzcBmxS13TzsidEnR::new(((self.bits >> 6) & 3) as u8)
    }
    #[doc = "Bits 8:9"]
    #[inline(always)]
    pub fn tzc_bmx_s14_tzsid_en(&self) -> TzcBmxS14TzsidEnR {
        TzcBmxS14TzsidEnR::new(((self.bits >> 8) & 3) as u8)
    }
    #[doc = "Bits 10:11"]
    #[inline(always)]
    pub fn tzc_bmx_s15_tzsid_en(&self) -> TzcBmxS15TzsidEnR {
        TzcBmxS15TzsidEnR::new(((self.bits >> 10) & 3) as u8)
    }
    #[doc = "Bits 12:13"]
    #[inline(always)]
    pub fn tzc_bmx_s16_tzsid_en(&self) -> TzcBmxS16TzsidEnR {
        TzcBmxS16TzsidEnR::new(((self.bits >> 12) & 3) as u8)
    }
    #[doc = "Bits 14:15"]
    #[inline(always)]
    pub fn tzc_bmx_s17_tzsid_en(&self) -> TzcBmxS17TzsidEnR {
        TzcBmxS17TzsidEnR::new(((self.bits >> 14) & 3) as u8)
    }
    #[doc = "Bits 16:17"]
    #[inline(always)]
    pub fn tzc_bmx_s18_tzsid_en(&self) -> TzcBmxS18TzsidEnR {
        TzcBmxS18TzsidEnR::new(((self.bits >> 16) & 3) as u8)
    }
    #[doc = "Bits 18:19"]
    #[inline(always)]
    pub fn tzc_bmx_s19_tzsid_en(&self) -> TzcBmxS19TzsidEnR {
        TzcBmxS19TzsidEnR::new(((self.bits >> 18) & 3) as u8)
    }
    #[doc = "Bits 20:21"]
    #[inline(always)]
    pub fn tzc_bmx_s1a_tzsid_en(&self) -> TzcBmxS1aTzsidEnR {
        TzcBmxS1aTzsidEnR::new(((self.bits >> 20) & 3) as u8)
    }
    #[doc = "Bits 22:23"]
    #[inline(always)]
    pub fn tzc_bmx_s1b_tzsid_en(&self) -> TzcBmxS1bTzsidEnR {
        TzcBmxS1bTzsidEnR::new(((self.bits >> 22) & 3) as u8)
    }
    #[doc = "Bits 24:25"]
    #[inline(always)]
    pub fn tzc_bmx_s1c_tzsid_en(&self) -> TzcBmxS1cTzsidEnR {
        TzcBmxS1cTzsidEnR::new(((self.bits >> 24) & 3) as u8)
    }
    #[doc = "Bits 26:27"]
    #[inline(always)]
    pub fn tzc_bmx_s1d_tzsid_en(&self) -> TzcBmxS1dTzsidEnR {
        TzcBmxS1dTzsidEnR::new(((self.bits >> 26) & 3) as u8)
    }
    #[doc = "Bits 28:29"]
    #[inline(always)]
    pub fn tzc_bmx_s1e_tzsid_en(&self) -> TzcBmxS1eTzsidEnR {
        TzcBmxS1eTzsidEnR::new(((self.bits >> 28) & 3) as u8)
    }
    #[doc = "Bits 30:31"]
    #[inline(always)]
    pub fn tzc_bmx_s1f_tzsid_en(&self) -> TzcBmxS1fTzsidEnR {
        TzcBmxS1fTzsidEnR::new(((self.bits >> 30) & 3) as u8)
    }
}
impl W {}
#[doc = "tzc_bmx_s1 register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_bmx_s1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_bmx_s1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TzcBmxS1Spec;
impl crate::RegisterSpec for TzcBmxS1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`tzc_bmx_s1::R`](R) reader structure"]
impl crate::Readable for TzcBmxS1Spec {}
#[doc = "`write(|w| ..)` method takes [`tzc_bmx_s1::W`](W) writer structure"]
impl crate::Writable for TzcBmxS1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets tzc_bmx_s1 to value 0xffff_ffff"]
impl crate::Resettable for TzcBmxS1Spec {
    const RESET_VALUE: u32 = 0xffff_ffff;
}
