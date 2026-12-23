#[doc = "Register `ch2cv` reader"]
pub type R = crate::R<Ch2cvSpec>;
#[doc = "Register `ch2cv` writer"]
pub type W = crate::W<Ch2cvSpec>;
#[doc = "Field `ch2val16` reader - < 16 bit capture/compare value of channel 2"]
pub type Ch2val16R = crate::FieldReader<u16>;
#[doc = "Field `ch2val16` writer - < 16 bit capture/compare value of channel 2"]
pub type Ch2val16W<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
impl R {
    #[doc = "Bits 0:15 - < 16 bit capture/compare value of channel 2"]
    #[inline(always)]
    pub fn ch2val16(&self) -> Ch2val16R {
        Ch2val16R::new((self.bits & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15 - < 16 bit capture/compare value of channel 2"]
    #[inline(always)]
    pub fn ch2val16(&mut self) -> Ch2val16W<'_, Ch2cvSpec> {
        Ch2val16W::new(self, 0)
    }
}
#[doc = "< TIMER channel 2 capture/compare value register\n\nYou can [`read`](crate::Reg::read) this register and get [`ch2cv::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ch2cv::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ch2cvSpec;
impl crate::RegisterSpec for Ch2cvSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ch2cv::R`](R) reader structure"]
impl crate::Readable for Ch2cvSpec {}
#[doc = "`write(|w| ..)` method takes [`ch2cv::W`](W) writer structure"]
impl crate::Writable for Ch2cvSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ch2cv to value 0"]
impl crate::Resettable for Ch2cvSpec {}
