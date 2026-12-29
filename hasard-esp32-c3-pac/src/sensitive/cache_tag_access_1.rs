#[doc = "Register `CACHE_TAG_ACCESS_1` reader"]
pub type R = crate::R<CacheTagAccess1Spec>;
#[doc = "Register `CACHE_TAG_ACCESS_1` writer"]
pub type W = crate::W<CacheTagAccess1Spec>;
#[doc = "Field `PRO_I_TAG_RD_ACS` reader - pro_i_tag_rd_acs"]
pub type ProITagRdAcsR = crate::BitReader;
#[doc = "Field `PRO_I_TAG_RD_ACS` writer - pro_i_tag_rd_acs"]
pub type ProITagRdAcsW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PRO_I_TAG_WR_ACS` reader - pro_i_tag_wr_acs"]
pub type ProITagWrAcsR = crate::BitReader;
#[doc = "Field `PRO_I_TAG_WR_ACS` writer - pro_i_tag_wr_acs"]
pub type ProITagWrAcsW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PRO_D_TAG_RD_ACS` reader - pro_d_tag_rd_acs"]
pub type ProDTagRdAcsR = crate::BitReader;
#[doc = "Field `PRO_D_TAG_RD_ACS` writer - pro_d_tag_rd_acs"]
pub type ProDTagRdAcsW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PRO_D_TAG_WR_ACS` reader - pro_d_tag_wr_acs"]
pub type ProDTagWrAcsR = crate::BitReader;
#[doc = "Field `PRO_D_TAG_WR_ACS` writer - pro_d_tag_wr_acs"]
pub type ProDTagWrAcsW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - pro_i_tag_rd_acs"]
    #[inline(always)]
    pub fn pro_i_tag_rd_acs(&self) -> ProITagRdAcsR {
        ProITagRdAcsR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - pro_i_tag_wr_acs"]
    #[inline(always)]
    pub fn pro_i_tag_wr_acs(&self) -> ProITagWrAcsR {
        ProITagWrAcsR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - pro_d_tag_rd_acs"]
    #[inline(always)]
    pub fn pro_d_tag_rd_acs(&self) -> ProDTagRdAcsR {
        ProDTagRdAcsR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - pro_d_tag_wr_acs"]
    #[inline(always)]
    pub fn pro_d_tag_wr_acs(&self) -> ProDTagWrAcsR {
        ProDTagWrAcsR::new(((self.bits >> 3) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - pro_i_tag_rd_acs"]
    #[inline(always)]
    pub fn pro_i_tag_rd_acs(&mut self) -> ProITagRdAcsW<'_, CacheTagAccess1Spec> {
        ProITagRdAcsW::new(self, 0)
    }
    #[doc = "Bit 1 - pro_i_tag_wr_acs"]
    #[inline(always)]
    pub fn pro_i_tag_wr_acs(&mut self) -> ProITagWrAcsW<'_, CacheTagAccess1Spec> {
        ProITagWrAcsW::new(self, 1)
    }
    #[doc = "Bit 2 - pro_d_tag_rd_acs"]
    #[inline(always)]
    pub fn pro_d_tag_rd_acs(&mut self) -> ProDTagRdAcsW<'_, CacheTagAccess1Spec> {
        ProDTagRdAcsW::new(self, 2)
    }
    #[doc = "Bit 3 - pro_d_tag_wr_acs"]
    #[inline(always)]
    pub fn pro_d_tag_wr_acs(&mut self) -> ProDTagWrAcsW<'_, CacheTagAccess1Spec> {
        ProDTagWrAcsW::new(self, 3)
    }
}
#[doc = "SENSITIVE_CACHE_TAG_ACCESS_1_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`cache_tag_access_1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cache_tag_access_1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CacheTagAccess1Spec;
impl crate::RegisterSpec for CacheTagAccess1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cache_tag_access_1::R`](R) reader structure"]
impl crate::Readable for CacheTagAccess1Spec {}
#[doc = "`write(|w| ..)` method takes [`cache_tag_access_1::W`](W) writer structure"]
impl crate::Writable for CacheTagAccess1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CACHE_TAG_ACCESS_1 to value 0x0f"]
impl crate::Resettable for CacheTagAccess1Spec {
    const RESET_VALUE: u32 = 0x0f;
}
