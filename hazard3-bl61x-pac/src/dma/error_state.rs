#[doc = "Register `error_state` reader"]
pub type R = crate::R<ErrorStateSpec>;
#[doc = "Register `error_state` writer"]
pub type W = crate::W<ErrorStateSpec>;
#[doc = "Field `dma_interrorstatus` reader - "]
pub type DmaInterrorstatusR = crate::FieldReader;
#[doc = "Field `dma_interrorstatus` writer - "]
pub type DmaInterrorstatusW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
impl R {
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn dma_interrorstatus(&self) -> DmaInterrorstatusR {
        DmaInterrorstatusR::new((self.bits & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn dma_interrorstatus(&mut self) -> DmaInterrorstatusW<'_, ErrorStateSpec> {
        DmaInterrorstatusW::new(self, 0)
    }
}
#[doc = "??\n\nYou can [`read`](crate::Reg::read) this register and get [`error_state::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`error_state::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ErrorStateSpec;
impl crate::RegisterSpec for ErrorStateSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`error_state::R`](R) reader structure"]
impl crate::Readable for ErrorStateSpec {}
#[doc = "`write(|w| ..)` method takes [`error_state::W`](W) writer structure"]
impl crate::Writable for ErrorStateSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets error_state to value 0"]
impl crate::Resettable for ErrorStateSpec {}
