#[doc = "Register `error_clear` reader"]
pub type R = crate::R<ErrorClearSpec>;
#[doc = "Register `error_clear` writer"]
pub type W = crate::W<ErrorClearSpec>;
#[doc = "Field `dma_interrclr` reader - "]
pub type DmaInterrclrR = crate::FieldReader;
#[doc = "Field `dma_interrclr` writer - "]
pub type DmaInterrclrW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
impl R {
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn dma_interrclr(&self) -> DmaInterrclrR {
        DmaInterrclrR::new((self.bits & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn dma_interrclr(&mut self) -> DmaInterrclrW<'_, ErrorClearSpec> {
        DmaInterrclrW::new(self, 0)
    }
}
#[doc = "??\n\nYou can [`read`](crate::Reg::read) this register and get [`error_clear::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`error_clear::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ErrorClearSpec;
impl crate::RegisterSpec for ErrorClearSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`error_clear::R`](R) reader structure"]
impl crate::Readable for ErrorClearSpec {}
#[doc = "`write(|w| ..)` method takes [`error_clear::W`](W) writer structure"]
impl crate::Writable for ErrorClearSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets error_clear to value 0"]
impl crate::Resettable for ErrorClearSpec {}
