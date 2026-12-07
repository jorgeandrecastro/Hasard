#[doc = "Register `tzc_bmx_tzmid_lock` reader"]
pub type R = crate::R<TzcBmxTzmidLockSpec>;
#[doc = "Register `tzc_bmx_tzmid_lock` writer"]
pub type W = crate::W<TzcBmxTzmidLockSpec>;
#[doc = "Field `tzc_usb_tzmid_lock` reader - "]
pub type TzcUsbTzmidLockR = crate::BitReader;
#[doc = "Field `tzc_wifi_tzmid_lock` reader - "]
pub type TzcWifiTzmidLockR = crate::BitReader;
#[doc = "Field `tzc_cci_tzmid_lock` reader - "]
pub type TzcCciTzmidLockR = crate::BitReader;
#[doc = "Field `tzc_sdhm_tzmid_lock` reader - "]
pub type TzcSdhmTzmidLockR = crate::BitReader;
#[doc = "Field `tzc_emaca_tzmid_lock` reader - "]
pub type TzcEmacaTzmidLockR = crate::BitReader;
#[doc = "Field `tzc_cpu_tzmid_lock` reader - "]
pub type TzcCpuTzmidLockR = crate::BitReader;
#[doc = "Field `tzc_dma_tzmid_lock` reader - "]
pub type TzcDmaTzmidLockR = crate::BitReader;
#[doc = "Field `tzc_sdum_tzmid_lock` reader - "]
pub type TzcSdumTzmidLockR = crate::BitReader;
impl R {
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn tzc_usb_tzmid_lock(&self) -> TzcUsbTzmidLockR {
        TzcUsbTzmidLockR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn tzc_wifi_tzmid_lock(&self) -> TzcWifiTzmidLockR {
        TzcWifiTzmidLockR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn tzc_cci_tzmid_lock(&self) -> TzcCciTzmidLockR {
        TzcCciTzmidLockR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn tzc_sdhm_tzmid_lock(&self) -> TzcSdhmTzmidLockR {
        TzcSdhmTzmidLockR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn tzc_emaca_tzmid_lock(&self) -> TzcEmacaTzmidLockR {
        TzcEmacaTzmidLockR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn tzc_cpu_tzmid_lock(&self) -> TzcCpuTzmidLockR {
        TzcCpuTzmidLockR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn tzc_dma_tzmid_lock(&self) -> TzcDmaTzmidLockR {
        TzcDmaTzmidLockR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn tzc_sdum_tzmid_lock(&self) -> TzcSdumTzmidLockR {
        TzcSdumTzmidLockR::new(((self.bits >> 11) & 1) != 0)
    }
}
impl W {}
#[doc = "tzc_bmx_tzmid_lock register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_bmx_tzmid_lock::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_bmx_tzmid_lock::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TzcBmxTzmidLockSpec;
impl crate::RegisterSpec for TzcBmxTzmidLockSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`tzc_bmx_tzmid_lock::R`](R) reader structure"]
impl crate::Readable for TzcBmxTzmidLockSpec {}
#[doc = "`write(|w| ..)` method takes [`tzc_bmx_tzmid_lock::W`](W) writer structure"]
impl crate::Writable for TzcBmxTzmidLockSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets tzc_bmx_tzmid_lock to value 0"]
impl crate::Resettable for TzcBmxTzmidLockSpec {}
