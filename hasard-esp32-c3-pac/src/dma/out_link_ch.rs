#[doc = "Register `OUT_LINK_CH%s` reader"]
pub type R = crate::R<OutLinkChSpec>;
#[doc = "Register `OUT_LINK_CH%s` writer"]
pub type W = crate::W<OutLinkChSpec>;
#[doc = "Field `OUTLINK_ADDR` reader - This register stores the 20 least significant bits of the first outlink descriptor's address."]
pub type OutlinkAddrR = crate::FieldReader<u32>;
#[doc = "Field `OUTLINK_ADDR` writer - This register stores the 20 least significant bits of the first outlink descriptor's address."]
pub type OutlinkAddrW<'a, REG> = crate::FieldWriter<'a, REG, 20, u32>;
#[doc = "Field `OUTLINK_STOP` reader - Set this bit to stop dealing with the outlink descriptors."]
pub type OutlinkStopR = crate::BitReader;
#[doc = "Field `OUTLINK_STOP` writer - Set this bit to stop dealing with the outlink descriptors."]
pub type OutlinkStopW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `OUTLINK_START` reader - Set this bit to start dealing with the outlink descriptors."]
pub type OutlinkStartR = crate::BitReader;
#[doc = "Field `OUTLINK_START` writer - Set this bit to start dealing with the outlink descriptors."]
pub type OutlinkStartW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `OUTLINK_RESTART` reader - Set this bit to restart a new outlink from the last address."]
pub type OutlinkRestartR = crate::BitReader;
#[doc = "Field `OUTLINK_RESTART` writer - Set this bit to restart a new outlink from the last address."]
pub type OutlinkRestartW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `OUTLINK_PARK` reader - 1: the outlink descriptor's FSM is in idle state. 0: the outlink descriptor's FSM is working."]
pub type OutlinkParkR = crate::BitReader;
impl R {
    #[doc = "Bits 0:19 - This register stores the 20 least significant bits of the first outlink descriptor's address."]
    #[inline(always)]
    pub fn outlink_addr(&self) -> OutlinkAddrR {
        OutlinkAddrR::new(self.bits & 0x000f_ffff)
    }
    #[doc = "Bit 20 - Set this bit to stop dealing with the outlink descriptors."]
    #[inline(always)]
    pub fn outlink_stop(&self) -> OutlinkStopR {
        OutlinkStopR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - Set this bit to start dealing with the outlink descriptors."]
    #[inline(always)]
    pub fn outlink_start(&self) -> OutlinkStartR {
        OutlinkStartR::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - Set this bit to restart a new outlink from the last address."]
    #[inline(always)]
    pub fn outlink_restart(&self) -> OutlinkRestartR {
        OutlinkRestartR::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - 1: the outlink descriptor's FSM is in idle state. 0: the outlink descriptor's FSM is working."]
    #[inline(always)]
    pub fn outlink_park(&self) -> OutlinkParkR {
        OutlinkParkR::new(((self.bits >> 23) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:19 - This register stores the 20 least significant bits of the first outlink descriptor's address."]
    #[inline(always)]
    pub fn outlink_addr(&mut self) -> OutlinkAddrW<'_, OutLinkChSpec> {
        OutlinkAddrW::new(self, 0)
    }
    #[doc = "Bit 20 - Set this bit to stop dealing with the outlink descriptors."]
    #[inline(always)]
    pub fn outlink_stop(&mut self) -> OutlinkStopW<'_, OutLinkChSpec> {
        OutlinkStopW::new(self, 20)
    }
    #[doc = "Bit 21 - Set this bit to start dealing with the outlink descriptors."]
    #[inline(always)]
    pub fn outlink_start(&mut self) -> OutlinkStartW<'_, OutLinkChSpec> {
        OutlinkStartW::new(self, 21)
    }
    #[doc = "Bit 22 - Set this bit to restart a new outlink from the last address."]
    #[inline(always)]
    pub fn outlink_restart(&mut self) -> OutlinkRestartW<'_, OutLinkChSpec> {
        OutlinkRestartW::new(self, 22)
    }
}
#[doc = "DMA_OUT_LINK_CH%s_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`out_link_ch::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`out_link_ch::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct OutLinkChSpec;
impl crate::RegisterSpec for OutLinkChSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`out_link_ch::R`](R) reader structure"]
impl crate::Readable for OutLinkChSpec {}
#[doc = "`write(|w| ..)` method takes [`out_link_ch::W`](W) writer structure"]
impl crate::Writable for OutLinkChSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets OUT_LINK_CH%s to value 0x0080_0000"]
impl crate::Resettable for OutLinkChSpec {
    const RESET_VALUE: u32 = 0x0080_0000;
}
