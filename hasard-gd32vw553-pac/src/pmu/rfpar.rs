#[doc = "Register `rfpar` reader"]
pub type R = crate::R<RfparSpec>;
#[doc = "Register `rfpar` writer"]
pub type W = crate::W<RfparSpec>;
#[doc = "Field `tim1_par` reader - < RF timing parameter 1"]
pub type Tim1ParR = crate::FieldReader;
#[doc = "Field `tim1_par` writer - < RF timing parameter 1"]
pub type Tim1ParW<'a, REG> = crate::FieldWriter<'a, REG, 7>;
#[doc = "Field `tim2_par` reader - < RF timing parameter 2"]
pub type Tim2ParR = crate::FieldReader;
#[doc = "Field `tim2_par` writer - < RF timing parameter 2"]
pub type Tim2ParW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `tim3_par` reader - < RF timing parameter 3"]
pub type Tim3ParR = crate::FieldReader;
#[doc = "Field `tim3_par` writer - < RF timing parameter 3"]
pub type Tim3ParW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `tim4_par` reader - < RF timing parameter 4"]
pub type Tim4ParR = crate::FieldReader;
#[doc = "Field `tim4_par` writer - < RF timing parameter 4"]
pub type Tim4ParW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `tim5_par` reader - < RF timing parameter 5"]
pub type Tim5ParR = crate::FieldReader;
#[doc = "Field `tim5_par` writer - < RF timing parameter 5"]
pub type Tim5ParW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `tim89_par` reader - < RF timing parameter 89"]
pub type Tim89ParR = crate::FieldReader;
#[doc = "Field `tim89_par` writer - < RF timing parameter 89"]
pub type Tim89ParW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `tim7_par` reader - < RF timing parameter 7"]
pub type Tim7ParR = crate::FieldReader;
#[doc = "Field `tim7_par` writer - < RF timing parameter 7"]
pub type Tim7ParW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
impl R {
    #[doc = "Bits 0:6 - < RF timing parameter 1"]
    #[inline(always)]
    pub fn tim1_par(&self) -> Tim1ParR {
        Tim1ParR::new((self.bits & 0x7f) as u8)
    }
    #[doc = "Bits 8:11 - < RF timing parameter 2"]
    #[inline(always)]
    pub fn tim2_par(&self) -> Tim2ParR {
        Tim2ParR::new(((self.bits >> 8) & 0x0f) as u8)
    }
    #[doc = "Bits 16:17 - < RF timing parameter 3"]
    #[inline(always)]
    pub fn tim3_par(&self) -> Tim3ParR {
        Tim3ParR::new(((self.bits >> 16) & 3) as u8)
    }
    #[doc = "Bits 18:19 - < RF timing parameter 4"]
    #[inline(always)]
    pub fn tim4_par(&self) -> Tim4ParR {
        Tim4ParR::new(((self.bits >> 18) & 3) as u8)
    }
    #[doc = "Bits 20:21 - < RF timing parameter 5"]
    #[inline(always)]
    pub fn tim5_par(&self) -> Tim5ParR {
        Tim5ParR::new(((self.bits >> 20) & 3) as u8)
    }
    #[doc = "Bits 24:27 - < RF timing parameter 89"]
    #[inline(always)]
    pub fn tim89_par(&self) -> Tim89ParR {
        Tim89ParR::new(((self.bits >> 24) & 0x0f) as u8)
    }
    #[doc = "Bits 28:30 - < RF timing parameter 7"]
    #[inline(always)]
    pub fn tim7_par(&self) -> Tim7ParR {
        Tim7ParR::new(((self.bits >> 28) & 7) as u8)
    }
}
impl W {
    #[doc = "Bits 0:6 - < RF timing parameter 1"]
    #[inline(always)]
    pub fn tim1_par(&mut self) -> Tim1ParW<'_, RfparSpec> {
        Tim1ParW::new(self, 0)
    }
    #[doc = "Bits 8:11 - < RF timing parameter 2"]
    #[inline(always)]
    pub fn tim2_par(&mut self) -> Tim2ParW<'_, RfparSpec> {
        Tim2ParW::new(self, 8)
    }
    #[doc = "Bits 16:17 - < RF timing parameter 3"]
    #[inline(always)]
    pub fn tim3_par(&mut self) -> Tim3ParW<'_, RfparSpec> {
        Tim3ParW::new(self, 16)
    }
    #[doc = "Bits 18:19 - < RF timing parameter 4"]
    #[inline(always)]
    pub fn tim4_par(&mut self) -> Tim4ParW<'_, RfparSpec> {
        Tim4ParW::new(self, 18)
    }
    #[doc = "Bits 20:21 - < RF timing parameter 5"]
    #[inline(always)]
    pub fn tim5_par(&mut self) -> Tim5ParW<'_, RfparSpec> {
        Tim5ParW::new(self, 20)
    }
    #[doc = "Bits 24:27 - < RF timing parameter 89"]
    #[inline(always)]
    pub fn tim89_par(&mut self) -> Tim89ParW<'_, RfparSpec> {
        Tim89ParW::new(self, 24)
    }
    #[doc = "Bits 28:30 - < RF timing parameter 7"]
    #[inline(always)]
    pub fn tim7_par(&mut self) -> Tim7ParW<'_, RfparSpec> {
        Tim7ParW::new(self, 28)
    }
}
#[doc = "< PMU RF timer parameter register\n\nYou can [`read`](crate::Reg::read) this register and get [`rfpar::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rfpar::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RfparSpec;
impl crate::RegisterSpec for RfparSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rfpar::R`](R) reader structure"]
impl crate::Readable for RfparSpec {}
#[doc = "`write(|w| ..)` method takes [`rfpar::W`](W) writer structure"]
impl crate::Writable for RfparSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets rfpar to value 0"]
impl crate::Resettable for RfparSpec {}
