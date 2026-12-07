#[doc = "Register `bus_state` reader"]
pub type R = crate::R<BusStateSpec>;
#[doc = "Field `transmit_busy` reader - Indicates that UART transmit bus is busy"]
pub use ReceiveBusyR as TransmitBusyR;
#[doc = "Indicates that UART receive bus is busy\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BusBusy {
    #[doc = "1: Bus is busy"]
    Busy = 1,
    #[doc = "0: Bus is not busy"]
    Idle = 0,
}
impl From<BusBusy> for bool {
    #[inline(always)]
    fn from(variant: BusBusy) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `receive_busy` reader - Indicates that UART receive bus is busy"]
pub type ReceiveBusyR = crate::BitReader<BusBusy>;
impl ReceiveBusyR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> BusBusy {
        match self.bits {
            true => BusBusy::Busy,
            false => BusBusy::Idle,
        }
    }
    #[doc = "Bus is busy"]
    #[inline(always)]
    pub fn is_busy(&self) -> bool {
        *self == BusBusy::Busy
    }
    #[doc = "Bus is not busy"]
    #[inline(always)]
    pub fn is_idle(&self) -> bool {
        *self == BusBusy::Idle
    }
}
impl R {
    #[doc = "Bit 0 - Indicates that UART transmit bus is busy"]
    #[inline(always)]
    pub fn transmit_busy(&self) -> TransmitBusyR {
        TransmitBusyR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Indicates that UART receive bus is busy"]
    #[inline(always)]
    pub fn receive_busy(&self) -> ReceiveBusyR {
        ReceiveBusyR::new(((self.bits >> 1) & 1) != 0)
    }
}
#[doc = "Bus state register\n\nYou can [`read`](crate::Reg::read) this register and get [`bus_state::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct BusStateSpec;
impl crate::RegisterSpec for BusStateSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`bus_state::R`](R) reader structure"]
impl crate::Readable for BusStateSpec {}
#[doc = "`reset()` method sets bus_state to value 0"]
impl crate::Resettable for BusStateSpec {}
