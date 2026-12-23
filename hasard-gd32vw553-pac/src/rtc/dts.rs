#[doc = "Register `dts` reader"]
pub type R = crate::R<DtsSpec>;
#[doc = "Register `dts` writer"]
pub type W = crate::W<DtsSpec>;
#[doc = "Field `dayu` reader - < date units in BCD code"]
pub type DayuR = crate::FieldReader;
#[doc = "Field `dayu` writer - < date units in BCD code"]
pub type DayuW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `dayt` reader - < date tens in BCD code"]
pub type DaytR = crate::FieldReader;
#[doc = "Field `dayt` writer - < date tens in BCD code"]
pub type DaytW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `monu` reader - < month units in BCD code"]
pub type MonuR = crate::FieldReader;
#[doc = "Field `monu` writer - < month units in BCD code"]
pub type MonuW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `mont` reader - < month tens in BCD code"]
pub type MontR = crate::BitReader;
#[doc = "Field `mont` writer - < month tens in BCD code"]
pub type MontW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `dow` reader - < day of week units"]
pub type DowR = crate::FieldReader;
#[doc = "Field `dow` writer - < day of week units"]
pub type DowW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
impl R {
    #[doc = "Bits 0:3 - < date units in BCD code"]
    #[inline(always)]
    pub fn dayu(&self) -> DayuR {
        DayuR::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:5 - < date tens in BCD code"]
    #[inline(always)]
    pub fn dayt(&self) -> DaytR {
        DaytR::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bits 8:11 - < month units in BCD code"]
    #[inline(always)]
    pub fn monu(&self) -> MonuR {
        MonuR::new(((self.bits >> 8) & 0x0f) as u8)
    }
    #[doc = "Bit 12 - < month tens in BCD code"]
    #[inline(always)]
    pub fn mont(&self) -> MontR {
        MontR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bits 13:15 - < day of week units"]
    #[inline(always)]
    pub fn dow(&self) -> DowR {
        DowR::new(((self.bits >> 13) & 7) as u8)
    }
}
impl W {
    #[doc = "Bits 0:3 - < date units in BCD code"]
    #[inline(always)]
    pub fn dayu(&mut self) -> DayuW<'_, DtsSpec> {
        DayuW::new(self, 0)
    }
    #[doc = "Bits 4:5 - < date tens in BCD code"]
    #[inline(always)]
    pub fn dayt(&mut self) -> DaytW<'_, DtsSpec> {
        DaytW::new(self, 4)
    }
    #[doc = "Bits 8:11 - < month units in BCD code"]
    #[inline(always)]
    pub fn monu(&mut self) -> MonuW<'_, DtsSpec> {
        MonuW::new(self, 8)
    }
    #[doc = "Bit 12 - < month tens in BCD code"]
    #[inline(always)]
    pub fn mont(&mut self) -> MontW<'_, DtsSpec> {
        MontW::new(self, 12)
    }
    #[doc = "Bits 13:15 - < day of week units"]
    #[inline(always)]
    pub fn dow(&mut self) -> DowW<'_, DtsSpec> {
        DowW::new(self, 13)
    }
}
#[doc = "< RTC date of timestamp register\n\nYou can [`read`](crate::Reg::read) this register and get [`dts::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dts::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DtsSpec;
impl crate::RegisterSpec for DtsSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dts::R`](R) reader structure"]
impl crate::Readable for DtsSpec {}
#[doc = "`write(|w| ..)` method takes [`dts::W`](W) writer structure"]
impl crate::Writable for DtsSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets dts to value 0"]
impl crate::Resettable for DtsSpec {}
