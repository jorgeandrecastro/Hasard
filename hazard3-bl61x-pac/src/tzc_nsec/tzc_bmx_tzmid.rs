#[doc = "Register `tzc_bmx_tzmid` reader"]
pub type R = crate::R<TzcBmxTzmidSpec>;
#[doc = "Register `tzc_bmx_tzmid` writer"]
pub type W = crate::W<TzcBmxTzmidSpec>;
#[doc = "Field `tzc_usb_tzmid` reader - "]
pub type TzcUsbTzmidR = crate::BitReader;
#[doc = "Field `tzc_wifi_tzmid` reader - "]
pub type TzcWifiTzmidR = crate::BitReader;
#[doc = "Field `tzc_cci_tzmid` reader - "]
pub type TzcCciTzmidR = crate::BitReader;
#[doc = "Field `tzc_sdhm_tzmid` reader - "]
pub type TzcSdhmTzmidR = crate::BitReader;
#[doc = "Field `tzc_emaca_tzmid` reader - "]
pub type TzcEmacaTzmidR = crate::BitReader;
#[doc = "Field `tzc_cpu_tzmid` reader - "]
pub type TzcCpuTzmidR = crate::BitReader;
#[doc = "Field `tzc_dma_tzmid` reader - "]
pub type TzcDmaTzmidR = crate::BitReader;
#[doc = "Field `tzc_sdum_tzmid` reader - "]
pub type TzcSdumTzmidR = crate::BitReader;
#[doc = "Field `tzc_usb_tzmid_sel` reader - "]
pub type TzcUsbTzmidSelR = crate::BitReader;
#[doc = "Field `tzc_wifi_tzmid_sel` reader - "]
pub type TzcWifiTzmidSelR = crate::BitReader;
#[doc = "Field `tzc_cci_tzmid_sel` reader - "]
pub type TzcCciTzmidSelR = crate::BitReader;
#[doc = "Field `tzc_sdhm_tzmid_sel` reader - "]
pub type TzcSdhmTzmidSelR = crate::BitReader;
#[doc = "Field `tzc_emaca_tzmid_sel` reader - "]
pub type TzcEmacaTzmidSelR = crate::BitReader;
#[doc = "Field `tzc_cpu_tzmid_sel` reader - "]
pub type TzcCpuTzmidSelR = crate::BitReader;
#[doc = "Field `tzc_dma_tzmid_sel` reader - "]
pub type TzcDmaTzmidSelR = crate::BitReader;
#[doc = "Field `tzc_sdum_tzmid_sel` reader - "]
pub type TzcSdumTzmidSelR = crate::BitReader;
impl R {
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn tzc_usb_tzmid(&self) -> TzcUsbTzmidR {
        TzcUsbTzmidR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn tzc_wifi_tzmid(&self) -> TzcWifiTzmidR {
        TzcWifiTzmidR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn tzc_cci_tzmid(&self) -> TzcCciTzmidR {
        TzcCciTzmidR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn tzc_sdhm_tzmid(&self) -> TzcSdhmTzmidR {
        TzcSdhmTzmidR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn tzc_emaca_tzmid(&self) -> TzcEmacaTzmidR {
        TzcEmacaTzmidR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn tzc_cpu_tzmid(&self) -> TzcCpuTzmidR {
        TzcCpuTzmidR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn tzc_dma_tzmid(&self) -> TzcDmaTzmidR {
        TzcDmaTzmidR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn tzc_sdum_tzmid(&self) -> TzcSdumTzmidR {
        TzcSdumTzmidR::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 18"]
    #[inline(always)]
    pub fn tzc_usb_tzmid_sel(&self) -> TzcUsbTzmidSelR {
        TzcUsbTzmidSelR::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19"]
    #[inline(always)]
    pub fn tzc_wifi_tzmid_sel(&self) -> TzcWifiTzmidSelR {
        TzcWifiTzmidSelR::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn tzc_cci_tzmid_sel(&self) -> TzcCciTzmidSelR {
        TzcCciTzmidSelR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn tzc_sdhm_tzmid_sel(&self) -> TzcSdhmTzmidSelR {
        TzcSdhmTzmidSelR::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn tzc_emaca_tzmid_sel(&self) -> TzcEmacaTzmidSelR {
        TzcEmacaTzmidSelR::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23"]
    #[inline(always)]
    pub fn tzc_cpu_tzmid_sel(&self) -> TzcCpuTzmidSelR {
        TzcCpuTzmidSelR::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn tzc_dma_tzmid_sel(&self) -> TzcDmaTzmidSelR {
        TzcDmaTzmidSelR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 27"]
    #[inline(always)]
    pub fn tzc_sdum_tzmid_sel(&self) -> TzcSdumTzmidSelR {
        TzcSdumTzmidSelR::new(((self.bits >> 27) & 1) != 0)
    }
}
impl W {}
#[doc = "tzc_bmx_tzmid register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_bmx_tzmid::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_bmx_tzmid::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TzcBmxTzmidSpec;
impl crate::RegisterSpec for TzcBmxTzmidSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`tzc_bmx_tzmid::R`](R) reader structure"]
impl crate::Readable for TzcBmxTzmidSpec {}
#[doc = "`write(|w| ..)` method takes [`tzc_bmx_tzmid::W`](W) writer structure"]
impl crate::Writable for TzcBmxTzmidSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets tzc_bmx_tzmid to value 0x09fc_0000"]
impl crate::Resettable for TzcBmxTzmidSpec {
    const RESET_VALUE: u32 = 0x09fc_0000;
}
