#[doc = "Register `CACHE_MMU_ACCESS_1` reader"]
pub type R = crate::R<CacheMmuAccess1Spec>;
#[doc = "Register `CACHE_MMU_ACCESS_1` writer"]
pub type W = crate::W<CacheMmuAccess1Spec>;
#[doc = "Field `PRO_MMU_RD_ACS` reader - pro_mmu_rd_acs"]
pub type ProMmuRdAcsR = crate::BitReader;
#[doc = "Field `PRO_MMU_RD_ACS` writer - pro_mmu_rd_acs"]
pub type ProMmuRdAcsW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PRO_MMU_WR_ACS` reader - pro_mmu_wr_acs"]
pub type ProMmuWrAcsR = crate::BitReader;
#[doc = "Field `PRO_MMU_WR_ACS` writer - pro_mmu_wr_acs"]
pub type ProMmuWrAcsW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - pro_mmu_rd_acs"]
    #[inline(always)]
    pub fn pro_mmu_rd_acs(&self) -> ProMmuRdAcsR {
        ProMmuRdAcsR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - pro_mmu_wr_acs"]
    #[inline(always)]
    pub fn pro_mmu_wr_acs(&self) -> ProMmuWrAcsR {
        ProMmuWrAcsR::new(((self.bits >> 1) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - pro_mmu_rd_acs"]
    #[inline(always)]
    pub fn pro_mmu_rd_acs(&mut self) -> ProMmuRdAcsW<'_, CacheMmuAccess1Spec> {
        ProMmuRdAcsW::new(self, 0)
    }
    #[doc = "Bit 1 - pro_mmu_wr_acs"]
    #[inline(always)]
    pub fn pro_mmu_wr_acs(&mut self) -> ProMmuWrAcsW<'_, CacheMmuAccess1Spec> {
        ProMmuWrAcsW::new(self, 1)
    }
}
#[doc = "SENSITIVE_CACHE_MMU_ACCESS_1_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`cache_mmu_access_1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cache_mmu_access_1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CacheMmuAccess1Spec;
impl crate::RegisterSpec for CacheMmuAccess1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cache_mmu_access_1::R`](R) reader structure"]
impl crate::Readable for CacheMmuAccess1Spec {}
#[doc = "`write(|w| ..)` method takes [`cache_mmu_access_1::W`](W) writer structure"]
impl crate::Writable for CacheMmuAccess1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CACHE_MMU_ACCESS_1 to value 0x03"]
impl crate::Resettable for CacheMmuAccess1Spec {
    const RESET_VALUE: u32 = 0x03;
}
