#[doc = "Register `TEXT_OUT_1` reader"]
pub type R = crate::R<TextOut1Spec>;
#[doc = "Register `TEXT_OUT_1` writer"]
pub type W = crate::W<TextOut1Spec>;
#[doc = "Field `TEXT_OUT_1` reader - This bits stores text_out_1 that is a part of result text material."]
pub type TextOut1R = crate::FieldReader<u32>;
#[doc = "Field `TEXT_OUT_1` writer - This bits stores text_out_1 that is a part of result text material."]
pub type TextOut1W<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - This bits stores text_out_1 that is a part of result text material."]
    #[inline(always)]
    pub fn text_out_1(&self) -> TextOut1R {
        TextOut1R::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - This bits stores text_out_1 that is a part of result text material."]
    #[inline(always)]
    pub fn text_out_1(&mut self) -> TextOut1W<'_, TextOut1Spec> {
        TextOut1W::new(self, 0)
    }
}
#[doc = "result text material text_out_1 configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`text_out_1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`text_out_1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TextOut1Spec;
impl crate::RegisterSpec for TextOut1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`text_out_1::R`](R) reader structure"]
impl crate::Readable for TextOut1Spec {}
#[doc = "`write(|w| ..)` method takes [`text_out_1::W`](W) writer structure"]
impl crate::Writable for TextOut1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets TEXT_OUT_1 to value 0"]
impl crate::Resettable for TextOut1Spec {}
