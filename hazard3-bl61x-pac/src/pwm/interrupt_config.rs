#[doc = "Register `interrupt_config` reader"]
pub type R = crate::R<InterruptConfigSpec>;
#[doc = "Register `interrupt_config` writer"]
pub type W = crate::W<InterruptConfigSpec>;
#[doc = "Field `pwm0_int_sts` reader - "]
pub type Pwm0IntStsR = crate::BitReader;
#[doc = "Field `pwm0_int_sts` writer - "]
pub type Pwm0IntStsW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pwm1_int_sts` reader - "]
pub type Pwm1IntStsR = crate::BitReader;
#[doc = "Field `pwm1_int_sts` writer - "]
pub type Pwm1IntStsW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pwm0_int_clr` reader - "]
pub type Pwm0IntClrR = crate::BitReader;
#[doc = "Field `pwm0_int_clr` writer - "]
pub type Pwm0IntClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pwm1_int_clr` reader - "]
pub type Pwm1IntClrR = crate::BitReader;
#[doc = "Field `pwm1_int_clr` writer - "]
pub type Pwm1IntClrW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn pwm0_int_sts(&self) -> Pwm0IntStsR {
        Pwm0IntStsR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn pwm1_int_sts(&self) -> Pwm1IntStsR {
        Pwm1IntStsR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn pwm0_int_clr(&self) -> Pwm0IntClrR {
        Pwm0IntClrR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn pwm1_int_clr(&self) -> Pwm1IntClrR {
        Pwm1IntClrR::new(((self.bits >> 9) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn pwm0_int_sts(&mut self) -> Pwm0IntStsW<'_, InterruptConfigSpec> {
        Pwm0IntStsW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn pwm1_int_sts(&mut self) -> Pwm1IntStsW<'_, InterruptConfigSpec> {
        Pwm1IntStsW::new(self, 1)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn pwm0_int_clr(&mut self) -> Pwm0IntClrW<'_, InterruptConfigSpec> {
        Pwm0IntClrW::new(self, 8)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn pwm1_int_clr(&mut self) -> Pwm1IntClrW<'_, InterruptConfigSpec> {
        Pwm1IntClrW::new(self, 9)
    }
}
#[doc = "Interrupt state and clear register\n\nYou can [`read`](crate::Reg::read) this register and get [`interrupt_config::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`interrupt_config::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct InterruptConfigSpec;
impl crate::RegisterSpec for InterruptConfigSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`interrupt_config::R`](R) reader structure"]
impl crate::Readable for InterruptConfigSpec {}
#[doc = "`write(|w| ..)` method takes [`interrupt_config::W`](W) writer structure"]
impl crate::Writable for InterruptConfigSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets interrupt_config to value 0"]
impl crate::Resettable for InterruptConfigSpec {}
