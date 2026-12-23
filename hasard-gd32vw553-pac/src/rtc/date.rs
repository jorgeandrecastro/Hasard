#[doc = "Register `date` reader"]
pub type R = crate::R<DateSpec>;
#[doc = "Register `date` writer"]
pub type W = crate::W<DateSpec>;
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
#[doc = "Field `yru` reader - < year units in BCD code"]
pub type YruR = crate::FieldReader;
#[doc = "Field `yru` writer - < year units in BCD code"]
pub type YruW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `yrt` reader - < year tens in BCD code"]
pub type YrtR = crate::FieldReader;
#[doc = "Field `yrt` writer - < year tens in BCD code"]
pub type YrtW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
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
    #[doc = "Bits 16:19 - < year units in BCD code"]
    #[inline(always)]
    pub fn yru(&self) -> YruR {
        YruR::new(((self.bits >> 16) & 0x0f) as u8)
    }
    #[doc = "Bits 20:23 - < year tens in BCD code"]
    #[inline(always)]
    pub fn yrt(&self) -> YrtR {
        YrtR::new(((self.bits >> 20) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:3 - < date units in BCD code"]
    #[inline(always)]
    pub fn dayu(&mut self) -> DayuW<'_, DateSpec> {
        DayuW::new(self, 0)
    }
    #[doc = "Bits 4:5 - < date tens in BCD code"]
    #[inline(always)]
    pub fn dayt(&mut self) -> DaytW<'_, DateSpec> {
        DaytW::new(self, 4)
    }
    #[doc = "Bits 8:11 - < month units in BCD code"]
    #[inline(always)]
    pub fn monu(&mut self) -> MonuW<'_, DateSpec> {
        MonuW::new(self, 8)
    }
    #[doc = "Bit 12 - < month tens in BCD code"]
    #[inline(always)]
    pub fn mont(&mut self) -> MontW<'_, DateSpec> {
        MontW::new(self, 12)
    }
    #[doc = "Bits 13:15 - < day of week units"]
    #[inline(always)]
    pub fn dow(&mut self) -> DowW<'_, DateSpec> {
        DowW::new(self, 13)
    }
    #[doc = "Bits 16:19 - < year units in BCD code"]
    #[inline(always)]
    pub fn yru(&mut self) -> YruW<'_, DateSpec> {
        YruW::new(self, 16)
    }
    #[doc = "Bits 20:23 - < year tens in BCD code"]
    #[inline(always)]
    pub fn yrt(&mut self) -> YrtW<'_, DateSpec> {
        YrtW::new(self, 20)
    }
}
#[doc = "< RTC date register\n\nYou can [`read`](crate::Reg::read) this register and get [`date::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`date::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DateSpec;
impl crate::RegisterSpec for DateSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`date::R`](R) reader structure"]
impl crate::Readable for DateSpec {}
#[doc = "`write(|w| ..)` method takes [`date::W`](W) writer structure"]
impl crate::Writable for DateSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets date to value 0"]
impl crate::Resettable for DateSpec {}
