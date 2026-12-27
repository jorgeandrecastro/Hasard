#[doc = "Register `digtal_vdd` reader"]
pub type R = crate::R<DigtalVddSpec>;
#[doc = "Register `digtal_vdd` writer"]
pub type W = crate::W<DigtalVddSpec>;
#[doc = "Field `dig_vdd_sleep` reader - "]
pub type DigVddSleepR = crate::FieldReader;
#[doc = "Field `dig_vdd_sleep` writer - "]
pub type DigVddSleepW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `dig_vdd_active` reader - "]
pub type DigVddActiveR = crate::FieldReader;
#[doc = "Field `dig_vdd_active` writer - "]
pub type DigVddActiveW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `aon_vdd_sleep` reader - "]
pub type AonVddSleepR = crate::FieldReader;
#[doc = "Field `aon_vdd_sleep` writer - "]
pub type AonVddSleepW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `aon_vdd_active` reader - "]
pub type AonVddActiveR = crate::FieldReader;
#[doc = "Field `aon_vdd_active` writer - "]
pub type AonVddActiveW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
impl R {
    #[doc = "Bits 0:3"]
    #[inline(always)]
    pub fn dig_vdd_sleep(&self) -> DigVddSleepR {
        DigVddSleepR::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:7"]
    #[inline(always)]
    pub fn dig_vdd_active(&self) -> DigVddActiveR {
        DigVddActiveR::new(((self.bits >> 4) & 0x0f) as u8)
    }
    #[doc = "Bits 8:11"]
    #[inline(always)]
    pub fn aon_vdd_sleep(&self) -> AonVddSleepR {
        AonVddSleepR::new(((self.bits >> 8) & 0x0f) as u8)
    }
    #[doc = "Bits 12:15"]
    #[inline(always)]
    pub fn aon_vdd_active(&self) -> AonVddActiveR {
        AonVddActiveR::new(((self.bits >> 12) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:3"]
    #[inline(always)]
    pub fn dig_vdd_sleep(&mut self) -> DigVddSleepW<'_, DigtalVddSpec> {
        DigVddSleepW::new(self, 0)
    }
    #[doc = "Bits 4:7"]
    #[inline(always)]
    pub fn dig_vdd_active(&mut self) -> DigVddActiveW<'_, DigtalVddSpec> {
        DigVddActiveW::new(self, 4)
    }
    #[doc = "Bits 8:11"]
    #[inline(always)]
    pub fn aon_vdd_sleep(&mut self) -> AonVddSleepW<'_, DigtalVddSpec> {
        AonVddSleepW::new(self, 8)
    }
    #[doc = "Bits 12:15"]
    #[inline(always)]
    pub fn aon_vdd_active(&mut self) -> AonVddActiveW<'_, DigtalVddSpec> {
        AonVddActiveW::new(self, 12)
    }
}
#[doc = "digtal_vdd register\n\nYou can [`read`](crate::Reg::read) this register and get [`digtal_vdd::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`digtal_vdd::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DigtalVddSpec;
impl crate::RegisterSpec for DigtalVddSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`digtal_vdd::R`](R) reader structure"]
impl crate::Readable for DigtalVddSpec {}
#[doc = "`write(|w| ..)` method takes [`digtal_vdd::W`](W) writer structure"]
impl crate::Writable for DigtalVddSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets digtal_vdd to value 0"]
impl crate::Resettable for DigtalVddSpec {}
