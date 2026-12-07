#[doc = "Register `base_clock` reader"]
pub type R = crate::R<BaseClockSpec>;
#[doc = "Register `base_clock` writer"]
pub type W = crate::W<BaseClockSpec>;
#[doc = "Field `divide_low` reader - Lower half of base clock dividing factor"]
pub type DivideLowR = crate::FieldReader<u16>;
#[doc = "Field `divide_low` writer - Lower half of base clock dividing factor"]
pub type DivideLowW<'a, REG> = crate::FieldWriter<'a, REG, 12, u16>;
#[doc = "Field `divide_high` reader - Higher half of base clock dividing factor"]
pub type DivideHighR = crate::FieldReader<u16>;
#[doc = "Field `divide_high` writer - Higher half of base clock dividing factor"]
pub type DivideHighW<'a, REG> = crate::FieldWriter<'a, REG, 12, u16>;
impl R {
    #[doc = "Bits 0:11 - Lower half of base clock dividing factor"]
    #[inline(always)]
    pub fn divide_low(&self) -> DivideLowR {
        DivideLowR::new((self.bits & 0x0fff) as u16)
    }
    #[doc = "Bits 16:27 - Higher half of base clock dividing factor"]
    #[inline(always)]
    pub fn divide_high(&self) -> DivideHighR {
        DivideHighR::new(((self.bits >> 16) & 0x0fff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:11 - Lower half of base clock dividing factor"]
    #[inline(always)]
    pub fn divide_low(&mut self) -> DivideLowW<'_, BaseClockSpec> {
        DivideLowW::new(self, 0)
    }
    #[doc = "Bits 16:27 - Higher half of base clock dividing factor"]
    #[inline(always)]
    pub fn divide_high(&mut self) -> DivideHighW<'_, BaseClockSpec> {
        DivideHighW::new(self, 16)
    }
}
#[doc = "Base clock divider\n\nYou can [`read`](crate::Reg::read) this register and get [`base_clock::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`base_clock::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct BaseClockSpec;
impl crate::RegisterSpec for BaseClockSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`base_clock::R`](R) reader structure"]
impl crate::Readable for BaseClockSpec {}
#[doc = "`write(|w| ..)` method takes [`base_clock::W`](W) writer structure"]
impl crate::Writable for BaseClockSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets base_clock to value 0x0001_0001"]
impl crate::Resettable for BaseClockSpec {
    const RESET_VALUE: u32 = 0x0001_0001;
}
