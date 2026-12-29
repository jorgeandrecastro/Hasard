#[doc = "Register `TO` reader"]
pub type R = crate::R<ToSpec>;
#[doc = "Register `TO` writer"]
pub type W = crate::W<ToSpec>;
#[doc = "Field `TIME_OUT_VALUE` reader - reg_time_out_value"]
pub type TimeOutValueR = crate::FieldReader;
#[doc = "Field `TIME_OUT_VALUE` writer - reg_time_out_value"]
pub type TimeOutValueW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Field `TIME_OUT_EN` reader - reg_time_out_en"]
pub type TimeOutEnR = crate::BitReader;
#[doc = "Field `TIME_OUT_EN` writer - reg_time_out_en"]
pub type TimeOutEnW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:4 - reg_time_out_value"]
    #[inline(always)]
    pub fn time_out_value(&self) -> TimeOutValueR {
        TimeOutValueR::new((self.bits & 0x1f) as u8)
    }
    #[doc = "Bit 5 - reg_time_out_en"]
    #[inline(always)]
    pub fn time_out_en(&self) -> TimeOutEnR {
        TimeOutEnR::new(((self.bits >> 5) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:4 - reg_time_out_value"]
    #[inline(always)]
    pub fn time_out_value(&mut self) -> TimeOutValueW<'_, ToSpec> {
        TimeOutValueW::new(self, 0)
    }
    #[doc = "Bit 5 - reg_time_out_en"]
    #[inline(always)]
    pub fn time_out_en(&mut self) -> TimeOutEnW<'_, ToSpec> {
        TimeOutEnW::new(self, 5)
    }
}
#[doc = "I2C_TO_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`to::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`to::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ToSpec;
impl crate::RegisterSpec for ToSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`to::R`](R) reader structure"]
impl crate::Readable for ToSpec {}
#[doc = "`write(|w| ..)` method takes [`to::W`](W) writer structure"]
impl crate::Writable for ToSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets TO to value 0x10"]
impl crate::Resettable for ToSpec {
    const RESET_VALUE: u32 = 0x10;
}
