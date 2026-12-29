#[doc = "Register `RSA_PD_CTRL` reader"]
pub type R = crate::R<RsaPdCtrlSpec>;
#[doc = "Register `RSA_PD_CTRL` writer"]
pub type W = crate::W<RsaPdCtrlSpec>;
#[doc = "Field `RSA_MEM_PD` reader - reg_rsa_mem_pd"]
pub type RsaMemPdR = crate::BitReader;
#[doc = "Field `RSA_MEM_PD` writer - reg_rsa_mem_pd"]
pub type RsaMemPdW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `RSA_MEM_FORCE_PU` reader - reg_rsa_mem_force_pu"]
pub type RsaMemForcePuR = crate::BitReader;
#[doc = "Field `RSA_MEM_FORCE_PU` writer - reg_rsa_mem_force_pu"]
pub type RsaMemForcePuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `RSA_MEM_FORCE_PD` reader - reg_rsa_mem_force_pd"]
pub type RsaMemForcePdR = crate::BitReader;
#[doc = "Field `RSA_MEM_FORCE_PD` writer - reg_rsa_mem_force_pd"]
pub type RsaMemForcePdW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - reg_rsa_mem_pd"]
    #[inline(always)]
    pub fn rsa_mem_pd(&self) -> RsaMemPdR {
        RsaMemPdR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - reg_rsa_mem_force_pu"]
    #[inline(always)]
    pub fn rsa_mem_force_pu(&self) -> RsaMemForcePuR {
        RsaMemForcePuR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - reg_rsa_mem_force_pd"]
    #[inline(always)]
    pub fn rsa_mem_force_pd(&self) -> RsaMemForcePdR {
        RsaMemForcePdR::new(((self.bits >> 2) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - reg_rsa_mem_pd"]
    #[inline(always)]
    pub fn rsa_mem_pd(&mut self) -> RsaMemPdW<'_, RsaPdCtrlSpec> {
        RsaMemPdW::new(self, 0)
    }
    #[doc = "Bit 1 - reg_rsa_mem_force_pu"]
    #[inline(always)]
    pub fn rsa_mem_force_pu(&mut self) -> RsaMemForcePuW<'_, RsaPdCtrlSpec> {
        RsaMemForcePuW::new(self, 1)
    }
    #[doc = "Bit 2 - reg_rsa_mem_force_pd"]
    #[inline(always)]
    pub fn rsa_mem_force_pd(&mut self) -> RsaMemForcePdW<'_, RsaPdCtrlSpec> {
        RsaMemForcePdW::new(self, 2)
    }
}
#[doc = "rsa memory power control register\n\nYou can [`read`](crate::Reg::read) this register and get [`rsa_pd_ctrl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rsa_pd_ctrl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RsaPdCtrlSpec;
impl crate::RegisterSpec for RsaPdCtrlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rsa_pd_ctrl::R`](R) reader structure"]
impl crate::Readable for RsaPdCtrlSpec {}
#[doc = "`write(|w| ..)` method takes [`rsa_pd_ctrl::W`](W) writer structure"]
impl crate::Writable for RsaPdCtrlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets RSA_PD_CTRL to value 0x01"]
impl crate::Resettable for RsaPdCtrlSpec {
    const RESET_VALUE: u32 = 0x01;
}
