#[doc = "Register `interval` reader"]
pub type R = crate::R<IntervalSpec>;
#[doc = "Register `interval` writer"]
pub type W = crate::W<IntervalSpec>;
#[doc = "Field `interval` reader - < interval cycle"]
pub type IntervalR = crate::FieldReader<u16>;
#[doc = "Field `interval` writer - < interval cycle"]
pub type IntervalW<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
impl R {
    #[doc = "Bits 0:15 - < interval cycle"]
    #[inline(always)]
    pub fn interval(&self) -> IntervalR {
        IntervalR::new((self.bits & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15 - < interval cycle"]
    #[inline(always)]
    pub fn interval(&mut self) -> IntervalW<'_, IntervalSpec> {
        IntervalW::new(self, 0)
    }
}
#[doc = "< QSPI interval register\n\nYou can [`read`](crate::Reg::read) this register and get [`interval::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`interval::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IntervalSpec;
impl crate::RegisterSpec for IntervalSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`interval::R`](R) reader structure"]
impl crate::Readable for IntervalSpec {}
#[doc = "`write(|w| ..)` method takes [`interval::W`](W) writer structure"]
impl crate::Writable for IntervalSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets interval to value 0"]
impl crate::Resettable for IntervalSpec {}
