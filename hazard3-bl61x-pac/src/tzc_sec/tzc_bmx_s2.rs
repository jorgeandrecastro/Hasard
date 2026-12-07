#[doc = "Register `tzc_bmx_s2` reader"]
pub type R = crate::R<TzcBmxS2Spec>;
#[doc = "Register `tzc_bmx_s2` writer"]
pub type W = crate::W<TzcBmxS2Spec>;
#[doc = "Field `tzc_bmx_s20_tzsid_en` reader - "]
pub type TzcBmxS20TzsidEnR = crate::FieldReader;
#[doc = "Field `tzc_bmx_s20_tzsid_en` writer - "]
pub type TzcBmxS20TzsidEnW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `tzc_bmx_s21_tzsid_en` reader - "]
pub type TzcBmxS21TzsidEnR = crate::FieldReader;
#[doc = "Field `tzc_bmx_s21_tzsid_en` writer - "]
pub type TzcBmxS21TzsidEnW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `tzc_bmx_s22_tzsid_en` reader - "]
pub type TzcBmxS22TzsidEnR = crate::FieldReader;
#[doc = "Field `tzc_bmx_s22_tzsid_en` writer - "]
pub type TzcBmxS22TzsidEnW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `tzc_bmx_s23_tzsid_en` reader - "]
pub type TzcBmxS23TzsidEnR = crate::FieldReader;
#[doc = "Field `tzc_bmx_s23_tzsid_en` writer - "]
pub type TzcBmxS23TzsidEnW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `tzc_bmx_s24_tzsid_en` reader - "]
pub type TzcBmxS24TzsidEnR = crate::FieldReader;
#[doc = "Field `tzc_bmx_s24_tzsid_en` writer - "]
pub type TzcBmxS24TzsidEnW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `tzc_bmx_s25_tzsid_en` reader - "]
pub type TzcBmxS25TzsidEnR = crate::FieldReader;
#[doc = "Field `tzc_bmx_s25_tzsid_en` writer - "]
pub type TzcBmxS25TzsidEnW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `tzc_bmx_s26_tzsid_en` reader - "]
pub type TzcBmxS26TzsidEnR = crate::FieldReader;
#[doc = "Field `tzc_bmx_s26_tzsid_en` writer - "]
pub type TzcBmxS26TzsidEnW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `tzc_bmx_s27_tzsid_en` reader - "]
pub type TzcBmxS27TzsidEnR = crate::FieldReader;
#[doc = "Field `tzc_bmx_s27_tzsid_en` writer - "]
pub type TzcBmxS27TzsidEnW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `tzc_bmx_s28_tzsid_en` reader - "]
pub type TzcBmxS28TzsidEnR = crate::FieldReader;
#[doc = "Field `tzc_bmx_s28_tzsid_en` writer - "]
pub type TzcBmxS28TzsidEnW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `tzc_bmx_s29_tzsid_en` reader - "]
pub type TzcBmxS29TzsidEnR = crate::FieldReader;
#[doc = "Field `tzc_bmx_s29_tzsid_en` writer - "]
pub type TzcBmxS29TzsidEnW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `tzc_bmx_s2a_tzsid_en` reader - "]
pub type TzcBmxS2aTzsidEnR = crate::FieldReader;
#[doc = "Field `tzc_bmx_s2a_tzsid_en` writer - "]
pub type TzcBmxS2aTzsidEnW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `tzc_bmx_s2b_tzsid_en` reader - "]
pub type TzcBmxS2bTzsidEnR = crate::FieldReader;
#[doc = "Field `tzc_bmx_s2b_tzsid_en` writer - "]
pub type TzcBmxS2bTzsidEnW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `tzc_bmx_s2c_tzsid_en` reader - "]
pub type TzcBmxS2cTzsidEnR = crate::FieldReader;
#[doc = "Field `tzc_bmx_s2c_tzsid_en` writer - "]
pub type TzcBmxS2cTzsidEnW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `tzc_bmx_s2d_tzsid_en` reader - "]
pub type TzcBmxS2dTzsidEnR = crate::FieldReader;
#[doc = "Field `tzc_bmx_s2d_tzsid_en` writer - "]
pub type TzcBmxS2dTzsidEnW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `tzc_bmx_s2e_tzsid_en` reader - "]
pub type TzcBmxS2eTzsidEnR = crate::FieldReader;
#[doc = "Field `tzc_bmx_s2e_tzsid_en` writer - "]
pub type TzcBmxS2eTzsidEnW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `tzc_bmx_s2f_tzsid_en` reader - "]
pub type TzcBmxS2fTzsidEnR = crate::FieldReader;
#[doc = "Field `tzc_bmx_s2f_tzsid_en` writer - "]
pub type TzcBmxS2fTzsidEnW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bits 0:1"]
    #[inline(always)]
    pub fn tzc_bmx_s20_tzsid_en(&self) -> TzcBmxS20TzsidEnR {
        TzcBmxS20TzsidEnR::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn tzc_bmx_s21_tzsid_en(&self) -> TzcBmxS21TzsidEnR {
        TzcBmxS21TzsidEnR::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bits 4:5"]
    #[inline(always)]
    pub fn tzc_bmx_s22_tzsid_en(&self) -> TzcBmxS22TzsidEnR {
        TzcBmxS22TzsidEnR::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bits 6:7"]
    #[inline(always)]
    pub fn tzc_bmx_s23_tzsid_en(&self) -> TzcBmxS23TzsidEnR {
        TzcBmxS23TzsidEnR::new(((self.bits >> 6) & 3) as u8)
    }
    #[doc = "Bits 8:9"]
    #[inline(always)]
    pub fn tzc_bmx_s24_tzsid_en(&self) -> TzcBmxS24TzsidEnR {
        TzcBmxS24TzsidEnR::new(((self.bits >> 8) & 3) as u8)
    }
    #[doc = "Bits 10:11"]
    #[inline(always)]
    pub fn tzc_bmx_s25_tzsid_en(&self) -> TzcBmxS25TzsidEnR {
        TzcBmxS25TzsidEnR::new(((self.bits >> 10) & 3) as u8)
    }
    #[doc = "Bits 12:13"]
    #[inline(always)]
    pub fn tzc_bmx_s26_tzsid_en(&self) -> TzcBmxS26TzsidEnR {
        TzcBmxS26TzsidEnR::new(((self.bits >> 12) & 3) as u8)
    }
    #[doc = "Bits 14:15"]
    #[inline(always)]
    pub fn tzc_bmx_s27_tzsid_en(&self) -> TzcBmxS27TzsidEnR {
        TzcBmxS27TzsidEnR::new(((self.bits >> 14) & 3) as u8)
    }
    #[doc = "Bits 16:17"]
    #[inline(always)]
    pub fn tzc_bmx_s28_tzsid_en(&self) -> TzcBmxS28TzsidEnR {
        TzcBmxS28TzsidEnR::new(((self.bits >> 16) & 3) as u8)
    }
    #[doc = "Bits 18:19"]
    #[inline(always)]
    pub fn tzc_bmx_s29_tzsid_en(&self) -> TzcBmxS29TzsidEnR {
        TzcBmxS29TzsidEnR::new(((self.bits >> 18) & 3) as u8)
    }
    #[doc = "Bits 20:21"]
    #[inline(always)]
    pub fn tzc_bmx_s2a_tzsid_en(&self) -> TzcBmxS2aTzsidEnR {
        TzcBmxS2aTzsidEnR::new(((self.bits >> 20) & 3) as u8)
    }
    #[doc = "Bits 22:23"]
    #[inline(always)]
    pub fn tzc_bmx_s2b_tzsid_en(&self) -> TzcBmxS2bTzsidEnR {
        TzcBmxS2bTzsidEnR::new(((self.bits >> 22) & 3) as u8)
    }
    #[doc = "Bits 24:25"]
    #[inline(always)]
    pub fn tzc_bmx_s2c_tzsid_en(&self) -> TzcBmxS2cTzsidEnR {
        TzcBmxS2cTzsidEnR::new(((self.bits >> 24) & 3) as u8)
    }
    #[doc = "Bits 26:27"]
    #[inline(always)]
    pub fn tzc_bmx_s2d_tzsid_en(&self) -> TzcBmxS2dTzsidEnR {
        TzcBmxS2dTzsidEnR::new(((self.bits >> 26) & 3) as u8)
    }
    #[doc = "Bits 28:29"]
    #[inline(always)]
    pub fn tzc_bmx_s2e_tzsid_en(&self) -> TzcBmxS2eTzsidEnR {
        TzcBmxS2eTzsidEnR::new(((self.bits >> 28) & 3) as u8)
    }
    #[doc = "Bits 30:31"]
    #[inline(always)]
    pub fn tzc_bmx_s2f_tzsid_en(&self) -> TzcBmxS2fTzsidEnR {
        TzcBmxS2fTzsidEnR::new(((self.bits >> 30) & 3) as u8)
    }
}
impl W {
    #[doc = "Bits 0:1"]
    #[inline(always)]
    pub fn tzc_bmx_s20_tzsid_en(&mut self) -> TzcBmxS20TzsidEnW<'_, TzcBmxS2Spec> {
        TzcBmxS20TzsidEnW::new(self, 0)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn tzc_bmx_s21_tzsid_en(&mut self) -> TzcBmxS21TzsidEnW<'_, TzcBmxS2Spec> {
        TzcBmxS21TzsidEnW::new(self, 2)
    }
    #[doc = "Bits 4:5"]
    #[inline(always)]
    pub fn tzc_bmx_s22_tzsid_en(&mut self) -> TzcBmxS22TzsidEnW<'_, TzcBmxS2Spec> {
        TzcBmxS22TzsidEnW::new(self, 4)
    }
    #[doc = "Bits 6:7"]
    #[inline(always)]
    pub fn tzc_bmx_s23_tzsid_en(&mut self) -> TzcBmxS23TzsidEnW<'_, TzcBmxS2Spec> {
        TzcBmxS23TzsidEnW::new(self, 6)
    }
    #[doc = "Bits 8:9"]
    #[inline(always)]
    pub fn tzc_bmx_s24_tzsid_en(&mut self) -> TzcBmxS24TzsidEnW<'_, TzcBmxS2Spec> {
        TzcBmxS24TzsidEnW::new(self, 8)
    }
    #[doc = "Bits 10:11"]
    #[inline(always)]
    pub fn tzc_bmx_s25_tzsid_en(&mut self) -> TzcBmxS25TzsidEnW<'_, TzcBmxS2Spec> {
        TzcBmxS25TzsidEnW::new(self, 10)
    }
    #[doc = "Bits 12:13"]
    #[inline(always)]
    pub fn tzc_bmx_s26_tzsid_en(&mut self) -> TzcBmxS26TzsidEnW<'_, TzcBmxS2Spec> {
        TzcBmxS26TzsidEnW::new(self, 12)
    }
    #[doc = "Bits 14:15"]
    #[inline(always)]
    pub fn tzc_bmx_s27_tzsid_en(&mut self) -> TzcBmxS27TzsidEnW<'_, TzcBmxS2Spec> {
        TzcBmxS27TzsidEnW::new(self, 14)
    }
    #[doc = "Bits 16:17"]
    #[inline(always)]
    pub fn tzc_bmx_s28_tzsid_en(&mut self) -> TzcBmxS28TzsidEnW<'_, TzcBmxS2Spec> {
        TzcBmxS28TzsidEnW::new(self, 16)
    }
    #[doc = "Bits 18:19"]
    #[inline(always)]
    pub fn tzc_bmx_s29_tzsid_en(&mut self) -> TzcBmxS29TzsidEnW<'_, TzcBmxS2Spec> {
        TzcBmxS29TzsidEnW::new(self, 18)
    }
    #[doc = "Bits 20:21"]
    #[inline(always)]
    pub fn tzc_bmx_s2a_tzsid_en(&mut self) -> TzcBmxS2aTzsidEnW<'_, TzcBmxS2Spec> {
        TzcBmxS2aTzsidEnW::new(self, 20)
    }
    #[doc = "Bits 22:23"]
    #[inline(always)]
    pub fn tzc_bmx_s2b_tzsid_en(&mut self) -> TzcBmxS2bTzsidEnW<'_, TzcBmxS2Spec> {
        TzcBmxS2bTzsidEnW::new(self, 22)
    }
    #[doc = "Bits 24:25"]
    #[inline(always)]
    pub fn tzc_bmx_s2c_tzsid_en(&mut self) -> TzcBmxS2cTzsidEnW<'_, TzcBmxS2Spec> {
        TzcBmxS2cTzsidEnW::new(self, 24)
    }
    #[doc = "Bits 26:27"]
    #[inline(always)]
    pub fn tzc_bmx_s2d_tzsid_en(&mut self) -> TzcBmxS2dTzsidEnW<'_, TzcBmxS2Spec> {
        TzcBmxS2dTzsidEnW::new(self, 26)
    }
    #[doc = "Bits 28:29"]
    #[inline(always)]
    pub fn tzc_bmx_s2e_tzsid_en(&mut self) -> TzcBmxS2eTzsidEnW<'_, TzcBmxS2Spec> {
        TzcBmxS2eTzsidEnW::new(self, 28)
    }
    #[doc = "Bits 30:31"]
    #[inline(always)]
    pub fn tzc_bmx_s2f_tzsid_en(&mut self) -> TzcBmxS2fTzsidEnW<'_, TzcBmxS2Spec> {
        TzcBmxS2fTzsidEnW::new(self, 30)
    }
}
#[doc = "tzc_bmx_s2 register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_bmx_s2::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_bmx_s2::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TzcBmxS2Spec;
impl crate::RegisterSpec for TzcBmxS2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`tzc_bmx_s2::R`](R) reader structure"]
impl crate::Readable for TzcBmxS2Spec {}
#[doc = "`write(|w| ..)` method takes [`tzc_bmx_s2::W`](W) writer structure"]
impl crate::Writable for TzcBmxS2Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets tzc_bmx_s2 to value 0xffff_ffff"]
impl crate::Resettable for TzcBmxS2Spec {
    const RESET_VALUE: u32 = 0xffff_ffff;
}
