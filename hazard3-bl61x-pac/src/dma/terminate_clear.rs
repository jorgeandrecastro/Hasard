#[doc = "Register `terminate_clear` reader"]
pub type R = crate::R<TerminateClearSpec>;
#[doc = "Register `terminate_clear` writer"]
pub type W = crate::W<TerminateClearSpec>;
#[doc = "Field `dma_inttcclear` reader - "]
pub type DmaInttcclearR = crate::FieldReader;
#[doc = "Field `dma_inttcclear` writer - "]
pub type DmaInttcclearW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
impl R {
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn dma_inttcclear(&self) -> DmaInttcclearR {
        DmaInttcclearR::new((self.bits & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn dma_inttcclear(&mut self) -> DmaInttcclearW<'_, TerminateClearSpec> {
        DmaInttcclearW::new(self, 0)
    }
}
#[doc = "??\n\nYou can [`read`](crate::Reg::read) this register and get [`terminate_clear::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`terminate_clear::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TerminateClearSpec;
impl crate::RegisterSpec for TerminateClearSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`terminate_clear::R`](R) reader structure"]
impl crate::Readable for TerminateClearSpec {}
#[doc = "`write(|w| ..)` method takes [`terminate_clear::W`](W) writer structure"]
impl crate::Writable for TerminateClearSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets terminate_clear to value 0"]
impl crate::Resettable for TerminateClearSpec {}
