#[doc = "Register `HOST_INF_SEL` reader"]
pub type R = crate::R<HostInfSelSpec>;
#[doc = "Register `HOST_INF_SEL` writer"]
pub type W = crate::W<HostInfSelSpec>;
#[doc = "Field `PERI_IO_SWAP` reader - reg_peri_io_swap"]
pub type PeriIoSwapR = crate::FieldReader;
#[doc = "Field `PERI_IO_SWAP` writer - reg_peri_io_swap"]
pub type PeriIoSwapW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
impl R {
    #[doc = "Bits 0:7 - reg_peri_io_swap"]
    #[inline(always)]
    pub fn peri_io_swap(&self) -> PeriIoSwapR {
        PeriIoSwapR::new((self.bits & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7 - reg_peri_io_swap"]
    #[inline(always)]
    pub fn peri_io_swap(&mut self) -> PeriIoSwapW<'_, HostInfSelSpec> {
        PeriIoSwapW::new(self, 0)
    }
}
#[doc = "APB_CTRL_HOST_INF_SEL_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`host_inf_sel::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`host_inf_sel::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct HostInfSelSpec;
impl crate::RegisterSpec for HostInfSelSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`host_inf_sel::R`](R) reader structure"]
impl crate::Readable for HostInfSelSpec {}
#[doc = "`write(|w| ..)` method takes [`host_inf_sel::W`](W) writer structure"]
impl crate::Writable for HostInfSelSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets HOST_INF_SEL to value 0"]
impl crate::Resettable for HostInfSelSpec {}
