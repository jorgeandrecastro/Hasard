#[doc = "Register `TEXT_OUT_3` reader"]
pub type R = crate::R<TextOut3Spec>;
#[doc = "Register `TEXT_OUT_3` writer"]
pub type W = crate::W<TextOut3Spec>;
#[doc = "Field `TEXT_OUT_3` reader - This bits stores text_out_3 that is a part of result text material."]
pub type TextOut3R = crate::FieldReader<u32>;
#[doc = "Field `TEXT_OUT_3` writer - This bits stores text_out_3 that is a part of result text material."]
pub type TextOut3W<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - This bits stores text_out_3 that is a part of result text material."]
    #[inline(always)]
    pub fn text_out_3(&self) -> TextOut3R {
        TextOut3R::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - This bits stores text_out_3 that is a part of result text material."]
    #[inline(always)]
    pub fn text_out_3(&mut self) -> TextOut3W<'_, TextOut3Spec> {
        TextOut3W::new(self, 0)
    }
}
#[doc = "result text material text_out_3 configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`text_out_3::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`text_out_3::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TextOut3Spec;
impl crate::RegisterSpec for TextOut3Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`text_out_3::R`](R) reader structure"]
impl crate::Readable for TextOut3Spec {}
#[doc = "`write(|w| ..)` method takes [`text_out_3::W`](W) writer structure"]
impl crate::Writable for TextOut3Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets TEXT_OUT_3 to value 0"]
impl crate::Resettable for TextOut3Spec {}
