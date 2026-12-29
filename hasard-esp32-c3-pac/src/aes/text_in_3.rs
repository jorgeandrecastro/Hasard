#[doc = "Register `TEXT_IN_3` reader"]
pub type R = crate::R<TextIn3Spec>;
#[doc = "Register `TEXT_IN_3` writer"]
pub type W = crate::W<TextIn3Spec>;
#[doc = "Field `TEXT_IN_3` reader - This bits stores text_in_3 that is a part of source text material."]
pub type TextIn3R = crate::FieldReader<u32>;
#[doc = "Field `TEXT_IN_3` writer - This bits stores text_in_3 that is a part of source text material."]
pub type TextIn3W<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - This bits stores text_in_3 that is a part of source text material."]
    #[inline(always)]
    pub fn text_in_3(&self) -> TextIn3R {
        TextIn3R::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - This bits stores text_in_3 that is a part of source text material."]
    #[inline(always)]
    pub fn text_in_3(&mut self) -> TextIn3W<'_, TextIn3Spec> {
        TextIn3W::new(self, 0)
    }
}
#[doc = "source text material text_in_3 configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`text_in_3::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`text_in_3::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TextIn3Spec;
impl crate::RegisterSpec for TextIn3Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`text_in_3::R`](R) reader structure"]
impl crate::Readable for TextIn3Spec {}
#[doc = "`write(|w| ..)` method takes [`text_in_3::W`](W) writer structure"]
impl crate::Writable for TextIn3Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets TEXT_IN_3 to value 0"]
impl crate::Resettable for TextIn3Spec {}
