#[doc = "Register `par2` reader"]
pub type R = crate::R<Par2Spec>;
#[doc = "Register `par2` writer"]
pub type W = crate::W<Par2Spec>;
#[doc = "Field `twk_sram0` reader - < wakeup time of SRAM0 domain"]
pub type TwkSram0R = crate::FieldReader;
#[doc = "Field `twk_sram0` writer - < wakeup time of SRAM0 domain"]
pub type TwkSram0W<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `twk_ble` reader - < wakeup time of BLE domain"]
pub type TwkBleR = crate::FieldReader;
#[doc = "Field `twk_ble` writer - < wakeup time of BLE domain"]
pub type TwkBleW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `twksram0en` reader - < use software value when wake up SRAM0 or not"]
pub type Twksram0enR = crate::BitReader;
#[doc = "Field `twksram0en` writer - < use software value when wake up SRAM0 or not"]
pub type Twksram0enW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `twkbleen` reader - < use software value when wake up BLE or not"]
pub type TwkbleenR = crate::BitReader;
#[doc = "Field `twkbleen` writer - < use software value when wake up BLE or not"]
pub type TwkbleenW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:7 - < wakeup time of SRAM0 domain"]
    #[inline(always)]
    pub fn twk_sram0(&self) -> TwkSram0R {
        TwkSram0R::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - < wakeup time of BLE domain"]
    #[inline(always)]
    pub fn twk_ble(&self) -> TwkBleR {
        TwkBleR::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bit 30 - < use software value when wake up SRAM0 or not"]
    #[inline(always)]
    pub fn twksram0en(&self) -> Twksram0enR {
        Twksram0enR::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - < use software value when wake up BLE or not"]
    #[inline(always)]
    pub fn twkbleen(&self) -> TwkbleenR {
        TwkbleenR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:7 - < wakeup time of SRAM0 domain"]
    #[inline(always)]
    pub fn twk_sram0(&mut self) -> TwkSram0W<'_, Par2Spec> {
        TwkSram0W::new(self, 0)
    }
    #[doc = "Bits 8:15 - < wakeup time of BLE domain"]
    #[inline(always)]
    pub fn twk_ble(&mut self) -> TwkBleW<'_, Par2Spec> {
        TwkBleW::new(self, 8)
    }
    #[doc = "Bit 30 - < use software value when wake up SRAM0 or not"]
    #[inline(always)]
    pub fn twksram0en(&mut self) -> Twksram0enW<'_, Par2Spec> {
        Twksram0enW::new(self, 30)
    }
    #[doc = "Bit 31 - < use software value when wake up BLE or not"]
    #[inline(always)]
    pub fn twkbleen(&mut self) -> TwkbleenW<'_, Par2Spec> {
        TwkbleenW::new(self, 31)
    }
}
#[doc = "< PMU parameter register 2\n\nYou can [`read`](crate::Reg::read) this register and get [`par2::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`par2::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Par2Spec;
impl crate::RegisterSpec for Par2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`par2::R`](R) reader structure"]
impl crate::Readable for Par2Spec {}
#[doc = "`write(|w| ..)` method takes [`par2::W`](W) writer structure"]
impl crate::Writable for Par2Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets par2 to value 0"]
impl crate::Resettable for Par2Spec {}
