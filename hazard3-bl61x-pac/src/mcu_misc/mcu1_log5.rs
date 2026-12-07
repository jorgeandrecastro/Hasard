#[doc = "Register `mcu1_log5` reader"]
pub type R = crate::R<Mcu1Log5Spec>;
#[doc = "Register `mcu1_log5` writer"]
pub type W = crate::W<Mcu1Log5Spec>;
#[doc = "Field `sts_mcu1_lockup` reader - "]
pub type StsMcu1LockupR = crate::BitReader;
#[doc = "Field `sts_mcu1_halted` reader - "]
pub type StsMcu1HaltedR = crate::BitReader;
#[doc = "Field `mcu1_ndm_rstn_req` reader - "]
pub type Mcu1NdmRstnReqR = crate::BitReader;
#[doc = "Field `mcu1_hart_rstn_req` reader - "]
pub type Mcu1HartRstnReqR = crate::BitReader;
impl R {
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn sts_mcu1_lockup(&self) -> StsMcu1LockupR {
        StsMcu1LockupR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn sts_mcu1_halted(&self) -> StsMcu1HaltedR {
        StsMcu1HaltedR::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn mcu1_ndm_rstn_req(&self) -> Mcu1NdmRstnReqR {
        Mcu1NdmRstnReqR::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29"]
    #[inline(always)]
    pub fn mcu1_hart_rstn_req(&self) -> Mcu1HartRstnReqR {
        Mcu1HartRstnReqR::new(((self.bits >> 29) & 1) != 0)
    }
}
impl W {}
#[doc = "mcu1_log5 register\n\nYou can [`read`](crate::Reg::read) this register and get [`mcu1_log5::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mcu1_log5::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Mcu1Log5Spec;
impl crate::RegisterSpec for Mcu1Log5Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mcu1_log5::R`](R) reader structure"]
impl crate::Readable for Mcu1Log5Spec {}
#[doc = "`write(|w| ..)` method takes [`mcu1_log5::W`](W) writer structure"]
impl crate::Writable for Mcu1Log5Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets mcu1_log5 to value 0"]
impl crate::Resettable for Mcu1Log5Spec {}
