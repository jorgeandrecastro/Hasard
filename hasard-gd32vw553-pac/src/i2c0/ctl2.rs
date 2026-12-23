#[doc = "Register `ctl2` reader"]
pub type R = crate::R<Ctl2Spec>;
#[doc = "Register `ctl2` writer"]
pub type W = crate::W<Ctl2Spec>;
#[doc = "Field `addm` reader - < address bit compare select"]
pub type AddmR = crate::FieldReader;
#[doc = "Field `addm` writer - < address bit compare select"]
pub type AddmW<'a, REG> = crate::FieldWriter<'a, REG, 7>;
impl R {
    #[doc = "Bits 9:15 - < address bit compare select"]
    #[inline(always)]
    pub fn addm(&self) -> AddmR {
        AddmR::new(((self.bits >> 9) & 0x7f) as u8)
    }
}
impl W {
    #[doc = "Bits 9:15 - < address bit compare select"]
    #[inline(always)]
    pub fn addm(&mut self) -> AddmW<'_, Ctl2Spec> {
        AddmW::new(self, 9)
    }
}
#[doc = "< I2C control register 2\n\nYou can [`read`](crate::Reg::read) this register and get [`ctl2::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctl2::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ctl2Spec;
impl crate::RegisterSpec for Ctl2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ctl2::R`](R) reader structure"]
impl crate::Readable for Ctl2Spec {}
#[doc = "`write(|w| ..)` method takes [`ctl2::W`](W) writer structure"]
impl crate::Writable for Ctl2Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ctl2 to value 0"]
impl crate::Resettable for Ctl2Spec {}
