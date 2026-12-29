#[doc = "Register `SDA_HOLD` reader"]
pub type R = crate::R<SdaHoldSpec>;
#[doc = "Register `SDA_HOLD` writer"]
pub type W = crate::W<SdaHoldSpec>;
#[doc = "Field `TIME` reader - reg_sda_hold_time"]
pub type TimeR = crate::FieldReader<u16>;
#[doc = "Field `TIME` writer - reg_sda_hold_time"]
pub type TimeW<'a, REG> = crate::FieldWriter<'a, REG, 9, u16>;
impl R {
    #[doc = "Bits 0:8 - reg_sda_hold_time"]
    #[inline(always)]
    pub fn time(&self) -> TimeR {
        TimeR::new((self.bits & 0x01ff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:8 - reg_sda_hold_time"]
    #[inline(always)]
    pub fn time(&mut self) -> TimeW<'_, SdaHoldSpec> {
        TimeW::new(self, 0)
    }
}
#[doc = "I2C_SDA_HOLD_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`sda_hold::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`sda_hold::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SdaHoldSpec;
impl crate::RegisterSpec for SdaHoldSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`sda_hold::R`](R) reader structure"]
impl crate::Readable for SdaHoldSpec {}
#[doc = "`write(|w| ..)` method takes [`sda_hold::W`](W) writer structure"]
impl crate::Writable for SdaHoldSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets SDA_HOLD to value 0"]
impl crate::Resettable for SdaHoldSpec {}
