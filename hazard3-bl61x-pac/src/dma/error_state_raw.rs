#[doc = "Register `error_state_raw` reader"]
pub type R = crate::R<ErrorStateRawSpec>;
#[doc = "Register `error_state_raw` writer"]
pub type W = crate::W<ErrorStateRawSpec>;
#[doc = "Field `dma_rawinterrorstatus` reader - "]
pub type DmaRawinterrorstatusR = crate::FieldReader;
#[doc = "Field `dma_rawinterrorstatus` writer - "]
pub type DmaRawinterrorstatusW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
impl R {
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn dma_rawinterrorstatus(&self) -> DmaRawinterrorstatusR {
        DmaRawinterrorstatusR::new((self.bits & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn dma_rawinterrorstatus(&mut self) -> DmaRawinterrorstatusW<'_, ErrorStateRawSpec> {
        DmaRawinterrorstatusW::new(self, 0)
    }
}
#[doc = "??\n\nYou can [`read`](crate::Reg::read) this register and get [`error_state_raw::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`error_state_raw::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ErrorStateRawSpec;
impl crate::RegisterSpec for ErrorStateRawSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`error_state_raw::R`](R) reader structure"]
impl crate::Readable for ErrorStateRawSpec {}
#[doc = "`write(|w| ..)` method takes [`error_state_raw::W`](W) writer structure"]
impl crate::Writable for ErrorStateRawSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets error_state_raw to value 0"]
impl crate::Resettable for ErrorStateRawSpec {}
