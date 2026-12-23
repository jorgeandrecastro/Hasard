#[doc = "Register `stat0` reader"]
pub type R = crate::R<Stat0Spec>;
#[doc = "Register `stat0` writer"]
pub type W = crate::W<Stat0Spec>;
#[doc = "Field `iem` reader - < IN FIFO empty flag"]
pub type IemR = crate::BitReader;
#[doc = "Field `iem` writer - < IN FIFO empty flag"]
pub type IemW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `inf` reader - < IN FIFO not full flag"]
pub type InfR = crate::BitReader;
#[doc = "Field `inf` writer - < IN FIFO not full flag"]
pub type InfW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `one` reader - < OUT FIFO not empty flag"]
pub type OneR = crate::BitReader;
#[doc = "Field `one` writer - < OUT FIFO not empty flag"]
pub type OneW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ofu` reader - < OUT FIFO full flag"]
pub type OfuR = crate::BitReader;
#[doc = "Field `ofu` writer - < OUT FIFO full flag"]
pub type OfuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `busy` reader - < busy flag"]
pub type BusyR = crate::BitReader;
#[doc = "Field `busy` writer - < busy flag"]
pub type BusyW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - < IN FIFO empty flag"]
    #[inline(always)]
    pub fn iem(&self) -> IemR {
        IemR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - < IN FIFO not full flag"]
    #[inline(always)]
    pub fn inf(&self) -> InfR {
        InfR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - < OUT FIFO not empty flag"]
    #[inline(always)]
    pub fn one(&self) -> OneR {
        OneR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - < OUT FIFO full flag"]
    #[inline(always)]
    pub fn ofu(&self) -> OfuR {
        OfuR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - < busy flag"]
    #[inline(always)]
    pub fn busy(&self) -> BusyR {
        BusyR::new(((self.bits >> 4) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - < IN FIFO empty flag"]
    #[inline(always)]
    pub fn iem(&mut self) -> IemW<'_, Stat0Spec> {
        IemW::new(self, 0)
    }
    #[doc = "Bit 1 - < IN FIFO not full flag"]
    #[inline(always)]
    pub fn inf(&mut self) -> InfW<'_, Stat0Spec> {
        InfW::new(self, 1)
    }
    #[doc = "Bit 2 - < OUT FIFO not empty flag"]
    #[inline(always)]
    pub fn one(&mut self) -> OneW<'_, Stat0Spec> {
        OneW::new(self, 2)
    }
    #[doc = "Bit 3 - < OUT FIFO full flag"]
    #[inline(always)]
    pub fn ofu(&mut self) -> OfuW<'_, Stat0Spec> {
        OfuW::new(self, 3)
    }
    #[doc = "Bit 4 - < busy flag"]
    #[inline(always)]
    pub fn busy(&mut self) -> BusyW<'_, Stat0Spec> {
        BusyW::new(self, 4)
    }
}
#[doc = "< status register 0\n\nYou can [`read`](crate::Reg::read) this register and get [`stat0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`stat0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Stat0Spec;
impl crate::RegisterSpec for Stat0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`stat0::R`](R) reader structure"]
impl crate::Readable for Stat0Spec {}
#[doc = "`write(|w| ..)` method takes [`stat0::W`](W) writer structure"]
impl crate::Writable for Stat0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets stat0 to value 0"]
impl crate::Resettable for Stat0Spec {}
