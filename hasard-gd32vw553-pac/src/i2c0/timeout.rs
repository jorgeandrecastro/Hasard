#[doc = "Register `timeout` reader"]
pub type R = crate::R<TimeoutSpec>;
#[doc = "Register `timeout` writer"]
pub type W = crate::W<TimeoutSpec>;
#[doc = "Field `bustoa` reader - < bus timeout A"]
pub type BustoaR = crate::FieldReader<u16>;
#[doc = "Field `bustoa` writer - < bus timeout A"]
pub type BustoaW<'a, REG> = crate::FieldWriter<'a, REG, 12, u16>;
#[doc = "Field `toidle` reader - < idle clock timeout detection"]
pub type ToidleR = crate::BitReader;
#[doc = "Field `toidle` writer - < idle clock timeout detection"]
pub type ToidleW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `toen` reader - < clock timeout detection enable"]
pub type ToenR = crate::BitReader;
#[doc = "Field `toen` writer - < clock timeout detection enable"]
pub type ToenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `bustob` reader - < bus timeout B"]
pub type BustobR = crate::FieldReader<u16>;
#[doc = "Field `bustob` writer - < bus timeout B"]
pub type BustobW<'a, REG> = crate::FieldWriter<'a, REG, 12, u16>;
#[doc = "Field `extoen` reader - < extended clock timeout detection enable"]
pub type ExtoenR = crate::BitReader;
#[doc = "Field `extoen` writer - < extended clock timeout detection enable"]
pub type ExtoenW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:11 - < bus timeout A"]
    #[inline(always)]
    pub fn bustoa(&self) -> BustoaR {
        BustoaR::new((self.bits & 0x0fff) as u16)
    }
    #[doc = "Bit 12 - < idle clock timeout detection"]
    #[inline(always)]
    pub fn toidle(&self) -> ToidleR {
        ToidleR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 15 - < clock timeout detection enable"]
    #[inline(always)]
    pub fn toen(&self) -> ToenR {
        ToenR::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bits 16:27 - < bus timeout B"]
    #[inline(always)]
    pub fn bustob(&self) -> BustobR {
        BustobR::new(((self.bits >> 16) & 0x0fff) as u16)
    }
    #[doc = "Bit 31 - < extended clock timeout detection enable"]
    #[inline(always)]
    pub fn extoen(&self) -> ExtoenR {
        ExtoenR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:11 - < bus timeout A"]
    #[inline(always)]
    pub fn bustoa(&mut self) -> BustoaW<'_, TimeoutSpec> {
        BustoaW::new(self, 0)
    }
    #[doc = "Bit 12 - < idle clock timeout detection"]
    #[inline(always)]
    pub fn toidle(&mut self) -> ToidleW<'_, TimeoutSpec> {
        ToidleW::new(self, 12)
    }
    #[doc = "Bit 15 - < clock timeout detection enable"]
    #[inline(always)]
    pub fn toen(&mut self) -> ToenW<'_, TimeoutSpec> {
        ToenW::new(self, 15)
    }
    #[doc = "Bits 16:27 - < bus timeout B"]
    #[inline(always)]
    pub fn bustob(&mut self) -> BustobW<'_, TimeoutSpec> {
        BustobW::new(self, 16)
    }
    #[doc = "Bit 31 - < extended clock timeout detection enable"]
    #[inline(always)]
    pub fn extoen(&mut self) -> ExtoenW<'_, TimeoutSpec> {
        ExtoenW::new(self, 31)
    }
}
#[doc = "< I2C timeout register\n\nYou can [`read`](crate::Reg::read) this register and get [`timeout::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timeout::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TimeoutSpec;
impl crate::RegisterSpec for TimeoutSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`timeout::R`](R) reader structure"]
impl crate::Readable for TimeoutSpec {}
#[doc = "`write(|w| ..)` method takes [`timeout::W`](W) writer structure"]
impl crate::Writable for TimeoutSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets timeout to value 0"]
impl crate::Resettable for TimeoutSpec {}
