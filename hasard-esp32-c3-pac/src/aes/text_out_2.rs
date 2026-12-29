#[doc = "Register `TEXT_OUT_2` reader"]
pub type R = crate::R<TextOut2Spec>;
#[doc = "Register `TEXT_OUT_2` writer"]
pub type W = crate::W<TextOut2Spec>;
#[doc = "Field `TEXT_OUT_2` reader - This bits stores text_out_2 that is a part of result text material."]
pub type TextOut2R = crate::FieldReader<u32>;
#[doc = "Field `TEXT_OUT_2` writer - This bits stores text_out_2 that is a part of result text material."]
pub type TextOut2W<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - This bits stores text_out_2 that is a part of result text material."]
    #[inline(always)]
    pub fn text_out_2(&self) -> TextOut2R {
        TextOut2R::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - This bits stores text_out_2 that is a part of result text material."]
    #[inline(always)]
    pub fn text_out_2(&mut self) -> TextOut2W<'_, TextOut2Spec> {
        TextOut2W::new(self, 0)
    }
}
#[doc = "result text material text_out_2 configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`text_out_2::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`text_out_2::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TextOut2Spec;
impl crate::RegisterSpec for TextOut2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`text_out_2::R`](R) reader structure"]
impl crate::Readable for TextOut2Spec {}
#[doc = "`write(|w| ..)` method takes [`text_out_2::W`](W) writer structure"]
impl crate::Writable for TextOut2Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets TEXT_OUT_2 to value 0"]
impl crate::Resettable for TextOut2Spec {}
