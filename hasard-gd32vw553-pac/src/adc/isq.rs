#[doc = "Register `isq` reader"]
pub type R = crate::R<IsqSpec>;
#[doc = "Register `isq` writer"]
pub type W = crate::W<IsqSpec>;
#[doc = "Field `isqn` reader - < x conversion in inserted sequence"]
pub type IsqnR = crate::FieldReader;
#[doc = "Field `isqn` writer - < x conversion in inserted sequence"]
pub type IsqnW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Field `il` reader - < inserted sequence length"]
pub type IlR = crate::FieldReader;
#[doc = "Field `il` writer - < inserted sequence length"]
pub type IlW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bits 0:4 - < x conversion in inserted sequence"]
    #[inline(always)]
    pub fn isqn(&self) -> IsqnR {
        IsqnR::new((self.bits & 0x1f) as u8)
    }
    #[doc = "Bits 20:21 - < inserted sequence length"]
    #[inline(always)]
    pub fn il(&self) -> IlR {
        IlR::new(((self.bits >> 20) & 3) as u8)
    }
}
impl W {
    #[doc = "Bits 0:4 - < x conversion in inserted sequence"]
    #[inline(always)]
    pub fn isqn(&mut self) -> IsqnW<'_, IsqSpec> {
        IsqnW::new(self, 0)
    }
    #[doc = "Bits 20:21 - < inserted sequence length"]
    #[inline(always)]
    pub fn il(&mut self) -> IlW<'_, IsqSpec> {
        IlW::new(self, 20)
    }
}
#[doc = "< ADC inserted sequence register\n\nYou can [`read`](crate::Reg::read) this register and get [`isq::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`isq::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IsqSpec;
impl crate::RegisterSpec for IsqSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`isq::R`](R) reader structure"]
impl crate::Readable for IsqSpec {}
#[doc = "`write(|w| ..)` method takes [`isq::W`](W) writer structure"]
impl crate::Writable for IsqSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets isq to value 0"]
impl crate::Resettable for IsqSpec {}
