#[doc = "Register `rft0` reader"]
pub type R = crate::R<Rft0Spec>;
#[doc = "Register `rft0` writer"]
pub type W = crate::W<Rft0Spec>;
#[doc = "Field `pabiast0` reader - < the PA(Power Amplifier) bias coarse tune value"]
pub type Pabiast0R = crate::FieldReader;
#[doc = "Field `pabiast0` writer - < the PA(Power Amplifier) bias coarse tune value"]
pub type Pabiast0W<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `pabiast1` reader - < the PA bias fine tune value"]
pub type Pabiast1R = crate::FieldReader;
#[doc = "Field `pabiast1` writer - < the PA bias fine tune value"]
pub type Pabiast1W<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `thecal` reader - < thermal meter calibration value"]
pub type ThecalR = crate::FieldReader;
#[doc = "Field `thecal` writer - < thermal meter calibration value"]
pub type ThecalW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `wifitxcal` reader - < WiFi transmit power calibration value"]
pub type WifitxcalR = crate::FieldReader;
#[doc = "Field `wifitxcal` writer - < WiFi transmit power calibration value"]
pub type WifitxcalW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `bletxcal` reader - < BLE transmit power calibration value"]
pub type BletxcalR = crate::FieldReader;
#[doc = "Field `bletxcal` writer - < BLE transmit power calibration value"]
pub type BletxcalW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
impl R {
    #[doc = "Bits 0:3 - < the PA(Power Amplifier) bias coarse tune value"]
    #[inline(always)]
    pub fn pabiast0(&self) -> Pabiast0R {
        Pabiast0R::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:7 - < the PA bias fine tune value"]
    #[inline(always)]
    pub fn pabiast1(&self) -> Pabiast1R {
        Pabiast1R::new(((self.bits >> 4) & 0x0f) as u8)
    }
    #[doc = "Bits 8:15 - < thermal meter calibration value"]
    #[inline(always)]
    pub fn thecal(&self) -> ThecalR {
        ThecalR::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:23 - < WiFi transmit power calibration value"]
    #[inline(always)]
    pub fn wifitxcal(&self) -> WifitxcalR {
        WifitxcalR::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bits 24:31 - < BLE transmit power calibration value"]
    #[inline(always)]
    pub fn bletxcal(&self) -> BletxcalR {
        BletxcalR::new(((self.bits >> 24) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:3 - < the PA(Power Amplifier) bias coarse tune value"]
    #[inline(always)]
    pub fn pabiast0(&mut self) -> Pabiast0W<'_, Rft0Spec> {
        Pabiast0W::new(self, 0)
    }
    #[doc = "Bits 4:7 - < the PA bias fine tune value"]
    #[inline(always)]
    pub fn pabiast1(&mut self) -> Pabiast1W<'_, Rft0Spec> {
        Pabiast1W::new(self, 4)
    }
    #[doc = "Bits 8:15 - < thermal meter calibration value"]
    #[inline(always)]
    pub fn thecal(&mut self) -> ThecalW<'_, Rft0Spec> {
        ThecalW::new(self, 8)
    }
    #[doc = "Bits 16:23 - < WiFi transmit power calibration value"]
    #[inline(always)]
    pub fn wifitxcal(&mut self) -> WifitxcalW<'_, Rft0Spec> {
        WifitxcalW::new(self, 16)
    }
    #[doc = "Bits 24:31 - < BLE transmit power calibration value"]
    #[inline(always)]
    pub fn bletxcal(&mut self) -> BletxcalW<'_, Rft0Spec> {
        BletxcalW::new(self, 24)
    }
}
#[doc = "< FMC RF Trim register 0\n\nYou can [`read`](crate::Reg::read) this register and get [`rft0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rft0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Rft0Spec;
impl crate::RegisterSpec for Rft0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rft0::R`](R) reader structure"]
impl crate::Readable for Rft0Spec {}
#[doc = "`write(|w| ..)` method takes [`rft0::W`](W) writer structure"]
impl crate::Writable for Rft0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets rft0 to value 0"]
impl crate::Resettable for Rft0Spec {}
