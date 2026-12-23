#[doc = "Register `ch1cv` reader"]
pub type R = crate::R<Ch1cvSpec>;
#[doc = "Register `ch1cv` writer"]
pub type W = crate::W<Ch1cvSpec>;
#[doc = "Field `ch1val16` reader - < 16 bit capture/compare value of channel 1"]
pub type Ch1val16R = crate::FieldReader<u16>;
#[doc = "Field `ch1val16` writer - < 16 bit capture/compare value of channel 1"]
pub type Ch1val16W<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
impl R {
    #[doc = "Bits 0:15 - < 16 bit capture/compare value of channel 1"]
    #[inline(always)]
    pub fn ch1val16(&self) -> Ch1val16R {
        Ch1val16R::new((self.bits & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15 - < 16 bit capture/compare value of channel 1"]
    #[inline(always)]
    pub fn ch1val16(&mut self) -> Ch1val16W<'_, Ch1cvSpec> {
        Ch1val16W::new(self, 0)
    }
}
#[doc = "< TIMER channel 1 capture/compare value register\n\nYou can [`read`](crate::Reg::read) this register and get [`ch1cv::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ch1cv::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ch1cvSpec;
impl crate::RegisterSpec for Ch1cvSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ch1cv::R`](R) reader structure"]
impl crate::Readable for Ch1cvSpec {}
#[doc = "`write(|w| ..)` method takes [`ch1cv::W`](W) writer structure"]
impl crate::Writable for Ch1cvSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ch1cv to value 0"]
impl crate::Resettable for Ch1cvSpec {}
