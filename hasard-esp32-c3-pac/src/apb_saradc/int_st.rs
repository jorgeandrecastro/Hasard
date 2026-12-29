#[doc = "Register `INT_ST` reader"]
pub type R = crate::R<IntStSpec>;
#[doc = "Field `APB_SARADC_THRES1_LOW_INT_ST` reader - saradc thres1 low interrupt state"]
pub type ApbSaradcThres1LowIntStR = crate::BitReader;
#[doc = "Field `APB_SARADC_THRES0_LOW_INT_ST` reader - saradc thres0 low interrupt state"]
pub type ApbSaradcThres0LowIntStR = crate::BitReader;
#[doc = "Field `APB_SARADC_THRES1_HIGH_INT_ST` reader - saradc thres1 high interrupt state"]
pub type ApbSaradcThres1HighIntStR = crate::BitReader;
#[doc = "Field `APB_SARADC_THRES0_HIGH_INT_ST` reader - saradc thres0 high interrupt state"]
pub type ApbSaradcThres0HighIntStR = crate::BitReader;
#[doc = "Field `APB_SARADC2_DONE_INT_ST` reader - saradc2 done interrupt state"]
pub type ApbSaradc2DoneIntStR = crate::BitReader;
#[doc = "Field `APB_SARADC1_DONE_INT_ST` reader - saradc1 done interrupt state"]
pub type ApbSaradc1DoneIntStR = crate::BitReader;
impl R {
    #[doc = "Bit 26 - saradc thres1 low interrupt state"]
    #[inline(always)]
    pub fn apb_saradc_thres1_low_int_st(&self) -> ApbSaradcThres1LowIntStR {
        ApbSaradcThres1LowIntStR::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - saradc thres0 low interrupt state"]
    #[inline(always)]
    pub fn apb_saradc_thres0_low_int_st(&self) -> ApbSaradcThres0LowIntStR {
        ApbSaradcThres0LowIntStR::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - saradc thres1 high interrupt state"]
    #[inline(always)]
    pub fn apb_saradc_thres1_high_int_st(&self) -> ApbSaradcThres1HighIntStR {
        ApbSaradcThres1HighIntStR::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - saradc thres0 high interrupt state"]
    #[inline(always)]
    pub fn apb_saradc_thres0_high_int_st(&self) -> ApbSaradcThres0HighIntStR {
        ApbSaradcThres0HighIntStR::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - saradc2 done interrupt state"]
    #[inline(always)]
    pub fn apb_saradc2_done_int_st(&self) -> ApbSaradc2DoneIntStR {
        ApbSaradc2DoneIntStR::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - saradc1 done interrupt state"]
    #[inline(always)]
    pub fn apb_saradc1_done_int_st(&self) -> ApbSaradc1DoneIntStR {
        ApbSaradc1DoneIntStR::new(((self.bits >> 31) & 1) != 0)
    }
}
#[doc = "digital saradc int register\n\nYou can [`read`](crate::Reg::read) this register and get [`int_st::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IntStSpec;
impl crate::RegisterSpec for IntStSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`int_st::R`](R) reader structure"]
impl crate::Readable for IntStSpec {}
#[doc = "`reset()` method sets INT_ST to value 0"]
impl crate::Resettable for IntStSpec {}
