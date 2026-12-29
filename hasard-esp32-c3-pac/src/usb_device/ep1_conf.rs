#[doc = "Register `EP1_CONF` reader"]
pub type R = crate::R<Ep1ConfSpec>;
#[doc = "Register `EP1_CONF` writer"]
pub type W = crate::W<Ep1ConfSpec>;
#[doc = "Field `WR_DONE` writer - Set this bit to indicate writing byte data to UART Tx FIFO is done."]
pub type WrDoneW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SERIAL_IN_EP_DATA_FREE` reader - 1'b1: Indicate UART Tx FIFO is not full and can write data into in. After writing USB_DEVICE_WR_DONE, this bit would be 0 until data in UART Tx FIFO is read by USB Host."]
pub type SerialInEpDataFreeR = crate::BitReader;
#[doc = "Field `SERIAL_OUT_EP_DATA_AVAIL` reader - 1'b1: Indicate there is data in UART Rx FIFO."]
pub type SerialOutEpDataAvailR = crate::BitReader;
impl R {
    #[doc = "Bit 1 - 1'b1: Indicate UART Tx FIFO is not full and can write data into in. After writing USB_DEVICE_WR_DONE, this bit would be 0 until data in UART Tx FIFO is read by USB Host."]
    #[inline(always)]
    pub fn serial_in_ep_data_free(&self) -> SerialInEpDataFreeR {
        SerialInEpDataFreeR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - 1'b1: Indicate there is data in UART Rx FIFO."]
    #[inline(always)]
    pub fn serial_out_ep_data_avail(&self) -> SerialOutEpDataAvailR {
        SerialOutEpDataAvailR::new(((self.bits >> 2) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Set this bit to indicate writing byte data to UART Tx FIFO is done."]
    #[inline(always)]
    pub fn wr_done(&mut self) -> WrDoneW<'_, Ep1ConfSpec> {
        WrDoneW::new(self, 0)
    }
}
#[doc = "USB_DEVICE_EP1_CONF_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`ep1_conf::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ep1_conf::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ep1ConfSpec;
impl crate::RegisterSpec for Ep1ConfSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ep1_conf::R`](R) reader structure"]
impl crate::Readable for Ep1ConfSpec {}
#[doc = "`write(|w| ..)` method takes [`ep1_conf::W`](W) writer structure"]
impl crate::Writable for Ep1ConfSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets EP1_CONF to value 0x02"]
impl crate::Resettable for Ep1ConfSpec {
    const RESET_VALUE: u32 = 0x02;
}
