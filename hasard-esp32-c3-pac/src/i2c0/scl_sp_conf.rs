#[doc = "Register `SCL_SP_CONF` reader"]
pub type R = crate::R<SclSpConfSpec>;
#[doc = "Register `SCL_SP_CONF` writer"]
pub type W = crate::W<SclSpConfSpec>;
#[doc = "Field `SCL_RST_SLV_EN` reader - reg_scl_rst_slv_en"]
pub type SclRstSlvEnR = crate::BitReader;
#[doc = "Field `SCL_RST_SLV_EN` writer - reg_scl_rst_slv_en"]
pub type SclRstSlvEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SCL_RST_SLV_NUM` reader - reg_scl_rst_slv_num"]
pub type SclRstSlvNumR = crate::FieldReader;
#[doc = "Field `SCL_RST_SLV_NUM` writer - reg_scl_rst_slv_num"]
pub type SclRstSlvNumW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Field `SCL_PD_EN` reader - reg_scl_pd_en"]
pub type SclPdEnR = crate::BitReader;
#[doc = "Field `SCL_PD_EN` writer - reg_scl_pd_en"]
pub type SclPdEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SDA_PD_EN` reader - reg_sda_pd_en"]
pub type SdaPdEnR = crate::BitReader;
#[doc = "Field `SDA_PD_EN` writer - reg_sda_pd_en"]
pub type SdaPdEnW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - reg_scl_rst_slv_en"]
    #[inline(always)]
    pub fn scl_rst_slv_en(&self) -> SclRstSlvEnR {
        SclRstSlvEnR::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:5 - reg_scl_rst_slv_num"]
    #[inline(always)]
    pub fn scl_rst_slv_num(&self) -> SclRstSlvNumR {
        SclRstSlvNumR::new(((self.bits >> 1) & 0x1f) as u8)
    }
    #[doc = "Bit 6 - reg_scl_pd_en"]
    #[inline(always)]
    pub fn scl_pd_en(&self) -> SclPdEnR {
        SclPdEnR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - reg_sda_pd_en"]
    #[inline(always)]
    pub fn sda_pd_en(&self) -> SdaPdEnR {
        SdaPdEnR::new(((self.bits >> 7) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - reg_scl_rst_slv_en"]
    #[inline(always)]
    pub fn scl_rst_slv_en(&mut self) -> SclRstSlvEnW<'_, SclSpConfSpec> {
        SclRstSlvEnW::new(self, 0)
    }
    #[doc = "Bits 1:5 - reg_scl_rst_slv_num"]
    #[inline(always)]
    pub fn scl_rst_slv_num(&mut self) -> SclRstSlvNumW<'_, SclSpConfSpec> {
        SclRstSlvNumW::new(self, 1)
    }
    #[doc = "Bit 6 - reg_scl_pd_en"]
    #[inline(always)]
    pub fn scl_pd_en(&mut self) -> SclPdEnW<'_, SclSpConfSpec> {
        SclPdEnW::new(self, 6)
    }
    #[doc = "Bit 7 - reg_sda_pd_en"]
    #[inline(always)]
    pub fn sda_pd_en(&mut self) -> SdaPdEnW<'_, SclSpConfSpec> {
        SdaPdEnW::new(self, 7)
    }
}
#[doc = "I2C_SCL_SP_CONF_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`scl_sp_conf::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`scl_sp_conf::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SclSpConfSpec;
impl crate::RegisterSpec for SclSpConfSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`scl_sp_conf::R`](R) reader structure"]
impl crate::Readable for SclSpConfSpec {}
#[doc = "`write(|w| ..)` method takes [`scl_sp_conf::W`](W) writer structure"]
impl crate::Writable for SclSpConfSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets SCL_SP_CONF to value 0"]
impl crate::Resettable for SclSpConfSpec {}
