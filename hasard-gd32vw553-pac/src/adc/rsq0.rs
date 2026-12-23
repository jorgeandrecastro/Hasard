#[doc = "Register `rsq0` reader"]
pub type R = crate::R<Rsq0Spec>;
#[doc = "Register `rsq0` writer"]
pub type W = crate::W<Rsq0Spec>;
#[doc = "Field `rsqn` reader - < x(x = 0..8) conversion in routine sequence"]
pub type RsqnR = crate::FieldReader;
#[doc = "Field `rsqn` writer - < x(x = 0..8) conversion in routine sequence"]
pub type RsqnW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Field `rl` reader - < routine channel sequence length"]
pub type RlR = crate::FieldReader;
#[doc = "Field `rl` writer - < routine channel sequence length"]
pub type RlW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
impl R {
    #[doc = "Bits 0:4 - < x(x = 0..8) conversion in routine sequence"]
    #[inline(always)]
    pub fn rsqn(&self) -> RsqnR {
        RsqnR::new((self.bits & 0x1f) as u8)
    }
    #[doc = "Bits 20:23 - < routine channel sequence length"]
    #[inline(always)]
    pub fn rl(&self) -> RlR {
        RlR::new(((self.bits >> 20) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:4 - < x(x = 0..8) conversion in routine sequence"]
    #[inline(always)]
    pub fn rsqn(&mut self) -> RsqnW<'_, Rsq0Spec> {
        RsqnW::new(self, 0)
    }
    #[doc = "Bits 20:23 - < routine channel sequence length"]
    #[inline(always)]
    pub fn rl(&mut self) -> RlW<'_, Rsq0Spec> {
        RlW::new(self, 20)
    }
}
#[doc = "< ADC routine sequence register 0\n\nYou can [`read`](crate::Reg::read) this register and get [`rsq0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rsq0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Rsq0Spec;
impl crate::RegisterSpec for Rsq0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rsq0::R`](R) reader structure"]
impl crate::Readable for Rsq0Spec {}
#[doc = "`write(|w| ..)` method takes [`rsq0::W`](W) writer structure"]
impl crate::Writable for Rsq0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets rsq0 to value 0"]
impl crate::Resettable for Rsq0Spec {}
