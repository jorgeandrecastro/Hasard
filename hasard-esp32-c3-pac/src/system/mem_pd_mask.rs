#[doc = "Register `MEM_PD_MASK` reader"]
pub type R = crate::R<MemPdMaskSpec>;
#[doc = "Register `MEM_PD_MASK` writer"]
pub type W = crate::W<MemPdMaskSpec>;
#[doc = "Field `LSLP_MEM_PD_MASK` reader - reg_lslp_mem_pd_mask"]
pub type LslpMemPdMaskR = crate::BitReader;
#[doc = "Field `LSLP_MEM_PD_MASK` writer - reg_lslp_mem_pd_mask"]
pub type LslpMemPdMaskW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - reg_lslp_mem_pd_mask"]
    #[inline(always)]
    pub fn lslp_mem_pd_mask(&self) -> LslpMemPdMaskR {
        LslpMemPdMaskR::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - reg_lslp_mem_pd_mask"]
    #[inline(always)]
    pub fn lslp_mem_pd_mask(&mut self) -> LslpMemPdMaskW<'_, MemPdMaskSpec> {
        LslpMemPdMaskW::new(self, 0)
    }
}
#[doc = "memory power down mask register\n\nYou can [`read`](crate::Reg::read) this register and get [`mem_pd_mask::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mem_pd_mask::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct MemPdMaskSpec;
impl crate::RegisterSpec for MemPdMaskSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mem_pd_mask::R`](R) reader structure"]
impl crate::Readable for MemPdMaskSpec {}
#[doc = "`write(|w| ..)` method takes [`mem_pd_mask::W`](W) writer structure"]
impl crate::Writable for MemPdMaskSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets MEM_PD_MASK to value 0x01"]
impl crate::Resettable for MemPdMaskSpec {
    const RESET_VALUE: u32 = 0x01;
}
