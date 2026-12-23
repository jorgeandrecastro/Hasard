#[doc = "Register `ch0cv` reader"]
pub type R = crate::R<Ch0cvSpec>;
#[doc = "Register `ch0cv` writer"]
pub type W = crate::W<Ch0cvSpec>;
#[doc = "Field `ch0val32` reader - < 16 bit capture/compare value of channel 0"]
pub type Ch0val32R = crate::FieldReader<u32>;
#[doc = "Field `ch0val32` writer - < 16 bit capture/compare value of channel 0"]
pub type Ch0val32W<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - < 16 bit capture/compare value of channel 0"]
    #[inline(always)]
    pub fn ch0val32(&self) -> Ch0val32R {
        Ch0val32R::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - < 16 bit capture/compare value of channel 0"]
    #[inline(always)]
    pub fn ch0val32(&mut self) -> Ch0val32W<'_, Ch0cvSpec> {
        Ch0val32W::new(self, 0)
    }
}
#[doc = "< TIMER channel 0 capture/compare value register\n\nYou can [`read`](crate::Reg::read) this register and get [`ch0cv::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ch0cv::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ch0cvSpec;
impl crate::RegisterSpec for Ch0cvSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ch0cv::R`](R) reader structure"]
impl crate::Readable for Ch0cvSpec {}
#[doc = "`write(|w| ..)` method takes [`ch0cv::W`](W) writer structure"]
impl crate::Writable for Ch0cvSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ch0cv to value 0"]
impl crate::Resettable for Ch0cvSpec {}
