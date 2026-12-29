#[doc = "Register `CH%s_RX_CONF1` reader"]
pub type R = crate::R<ChRxConf1Spec>;
#[doc = "Register `CH%s_RX_CONF1` writer"]
pub type W = crate::W<ChRxConf1Spec>;
#[doc = "Field `RX_EN` reader - reg_rx_en_ch2."]
pub type RxEnR = crate::BitReader;
#[doc = "Field `RX_EN` writer - reg_rx_en_ch2."]
pub type RxEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `MEM_WR_RST` writer - reg_mem_wr_rst_ch2."]
pub type MemWrRstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `APB_MEM_RST` writer - reg_apb_mem_rst_ch2."]
pub type ApbMemRstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `MEM_OWNER` reader - reg_mem_owner_ch2."]
pub type MemOwnerR = crate::BitReader;
#[doc = "Field `MEM_OWNER` writer - reg_mem_owner_ch2."]
pub type MemOwnerW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `RX_FILTER_EN` reader - reg_rx_filter_en_ch2."]
pub type RxFilterEnR = crate::BitReader;
#[doc = "Field `RX_FILTER_EN` writer - reg_rx_filter_en_ch2."]
pub type RxFilterEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `RX_FILTER_THRES` reader - reg_rx_filter_thres_ch2."]
pub type RxFilterThresR = crate::FieldReader;
#[doc = "Field `RX_FILTER_THRES` writer - reg_rx_filter_thres_ch2."]
pub type RxFilterThresW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `MEM_RX_WRAP_EN` reader - reg_mem_rx_wrap_en_ch2."]
pub type MemRxWrapEnR = crate::BitReader;
#[doc = "Field `MEM_RX_WRAP_EN` writer - reg_mem_rx_wrap_en_ch2."]
pub type MemRxWrapEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `AFIFO_RST` writer - reg_afifo_rst_ch2."]
pub type AfifoRstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CONF_UPDATE` writer - reg_conf_update_ch2."]
pub type ConfUpdateW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - reg_rx_en_ch2."]
    #[inline(always)]
    pub fn rx_en(&self) -> RxEnR {
        RxEnR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 3 - reg_mem_owner_ch2."]
    #[inline(always)]
    pub fn mem_owner(&self) -> MemOwnerR {
        MemOwnerR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - reg_rx_filter_en_ch2."]
    #[inline(always)]
    pub fn rx_filter_en(&self) -> RxFilterEnR {
        RxFilterEnR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bits 5:12 - reg_rx_filter_thres_ch2."]
    #[inline(always)]
    pub fn rx_filter_thres(&self) -> RxFilterThresR {
        RxFilterThresR::new(((self.bits >> 5) & 0xff) as u8)
    }
    #[doc = "Bit 13 - reg_mem_rx_wrap_en_ch2."]
    #[inline(always)]
    pub fn mem_rx_wrap_en(&self) -> MemRxWrapEnR {
        MemRxWrapEnR::new(((self.bits >> 13) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - reg_rx_en_ch2."]
    #[inline(always)]
    pub fn rx_en(&mut self) -> RxEnW<'_, ChRxConf1Spec> {
        RxEnW::new(self, 0)
    }
    #[doc = "Bit 1 - reg_mem_wr_rst_ch2."]
    #[inline(always)]
    pub fn mem_wr_rst(&mut self) -> MemWrRstW<'_, ChRxConf1Spec> {
        MemWrRstW::new(self, 1)
    }
    #[doc = "Bit 2 - reg_apb_mem_rst_ch2."]
    #[inline(always)]
    pub fn apb_mem_rst(&mut self) -> ApbMemRstW<'_, ChRxConf1Spec> {
        ApbMemRstW::new(self, 2)
    }
    #[doc = "Bit 3 - reg_mem_owner_ch2."]
    #[inline(always)]
    pub fn mem_owner(&mut self) -> MemOwnerW<'_, ChRxConf1Spec> {
        MemOwnerW::new(self, 3)
    }
    #[doc = "Bit 4 - reg_rx_filter_en_ch2."]
    #[inline(always)]
    pub fn rx_filter_en(&mut self) -> RxFilterEnW<'_, ChRxConf1Spec> {
        RxFilterEnW::new(self, 4)
    }
    #[doc = "Bits 5:12 - reg_rx_filter_thres_ch2."]
    #[inline(always)]
    pub fn rx_filter_thres(&mut self) -> RxFilterThresW<'_, ChRxConf1Spec> {
        RxFilterThresW::new(self, 5)
    }
    #[doc = "Bit 13 - reg_mem_rx_wrap_en_ch2."]
    #[inline(always)]
    pub fn mem_rx_wrap_en(&mut self) -> MemRxWrapEnW<'_, ChRxConf1Spec> {
        MemRxWrapEnW::new(self, 13)
    }
    #[doc = "Bit 14 - reg_afifo_rst_ch2."]
    #[inline(always)]
    pub fn afifo_rst(&mut self) -> AfifoRstW<'_, ChRxConf1Spec> {
        AfifoRstW::new(self, 14)
    }
    #[doc = "Bit 15 - reg_conf_update_ch2."]
    #[inline(always)]
    pub fn conf_update(&mut self) -> ConfUpdateW<'_, ChRxConf1Spec> {
        ConfUpdateW::new(self, 15)
    }
}
#[doc = "RMT_CH2CONF1_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`ch_rx_conf1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ch_rx_conf1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ChRxConf1Spec;
impl crate::RegisterSpec for ChRxConf1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ch_rx_conf1::R`](R) reader structure"]
impl crate::Readable for ChRxConf1Spec {}
#[doc = "`write(|w| ..)` method takes [`ch_rx_conf1::W`](W) writer structure"]
impl crate::Writable for ChRxConf1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CH%s_RX_CONF1 to value 0x01e8"]
impl crate::Resettable for ChRxConf1Spec {
    const RESET_VALUE: u32 = 0x01e8;
}
