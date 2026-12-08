#[doc = "Register `tzc_wifi_dbg` reader"]
pub type R = crate::R<TzcWifiDbgSpec>;
#[doc = "Field `tzc_mac_dbg_dis` reader - "]
pub type TzcMacDbgDisR = crate::BitReader;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn tzc_mac_dbg_dis(&self) -> TzcMacDbgDisR {
        TzcMacDbgDisR::new((self.bits & 1) != 0)
    }
}
#[doc = "tzc_wifi_dbg register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_wifi_dbg::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TzcWifiDbgSpec;
impl crate::RegisterSpec for TzcWifiDbgSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`tzc_wifi_dbg::R`](R) reader structure"]
impl crate::Readable for TzcWifiDbgSpec {}
#[doc = "`reset()` method sets tzc_wifi_dbg to value 0x01"]
impl crate::Resettable for TzcWifiDbgSpec {
    const RESET_VALUE: u32 = 0x01;
}
