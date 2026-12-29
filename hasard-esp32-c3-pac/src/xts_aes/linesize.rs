#[doc = "Register `LINESIZE` reader"]
pub type R = crate::R<LinesizeSpec>;
#[doc = "Register `LINESIZE` writer"]
pub type W = crate::W<LinesizeSpec>;
#[doc = "Field `LINESIZE` reader - This bit stores the line size parameter. 0: 16Byte, 1: 32Byte."]
pub type LinesizeR = crate::BitReader;
#[doc = "Field `LINESIZE` writer - This bit stores the line size parameter. 0: 16Byte, 1: 32Byte."]
pub type LinesizeW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - This bit stores the line size parameter. 0: 16Byte, 1: 32Byte."]
    #[inline(always)]
    pub fn linesize(&self) -> LinesizeR {
        LinesizeR::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - This bit stores the line size parameter. 0: 16Byte, 1: 32Byte."]
    #[inline(always)]
    pub fn linesize(&mut self) -> LinesizeW<'_, LinesizeSpec> {
        LinesizeW::new(self, 0)
    }
}
#[doc = "XTS-AES line-size register\n\nYou can [`read`](crate::Reg::read) this register and get [`linesize::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`linesize::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct LinesizeSpec;
impl crate::RegisterSpec for LinesizeSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`linesize::R`](R) reader structure"]
impl crate::Readable for LinesizeSpec {}
#[doc = "`write(|w| ..)` method takes [`linesize::W`](W) writer structure"]
impl crate::Writable for LinesizeSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets LINESIZE to value 0"]
impl crate::Resettable for LinesizeSpec {}
