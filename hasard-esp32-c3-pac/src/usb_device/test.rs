#[doc = "Register `TEST` reader"]
pub type R = crate::R<TestSpec>;
#[doc = "Register `TEST` writer"]
pub type W = crate::W<TestSpec>;
#[doc = "Field `ENABLE` reader - Enable test of the USB pad"]
pub type EnableR = crate::BitReader;
#[doc = "Field `ENABLE` writer - Enable test of the USB pad"]
pub type EnableW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `USB_OE` reader - USB pad oen in test"]
pub type UsbOeR = crate::BitReader;
#[doc = "Field `USB_OE` writer - USB pad oen in test"]
pub type UsbOeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `TX_DP` reader - USB D+ tx value in test"]
pub type TxDpR = crate::BitReader;
#[doc = "Field `TX_DP` writer - USB D+ tx value in test"]
pub type TxDpW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `TX_DM` reader - USB D- tx value in test"]
pub type TxDmR = crate::BitReader;
#[doc = "Field `TX_DM` writer - USB D- tx value in test"]
pub type TxDmW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - Enable test of the USB pad"]
    #[inline(always)]
    pub fn enable(&self) -> EnableR {
        EnableR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - USB pad oen in test"]
    #[inline(always)]
    pub fn usb_oe(&self) -> UsbOeR {
        UsbOeR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - USB D+ tx value in test"]
    #[inline(always)]
    pub fn tx_dp(&self) -> TxDpR {
        TxDpR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - USB D- tx value in test"]
    #[inline(always)]
    pub fn tx_dm(&self) -> TxDmR {
        TxDmR::new(((self.bits >> 3) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Enable test of the USB pad"]
    #[inline(always)]
    pub fn enable(&mut self) -> EnableW<'_, TestSpec> {
        EnableW::new(self, 0)
    }
    #[doc = "Bit 1 - USB pad oen in test"]
    #[inline(always)]
    pub fn usb_oe(&mut self) -> UsbOeW<'_, TestSpec> {
        UsbOeW::new(self, 1)
    }
    #[doc = "Bit 2 - USB D+ tx value in test"]
    #[inline(always)]
    pub fn tx_dp(&mut self) -> TxDpW<'_, TestSpec> {
        TxDpW::new(self, 2)
    }
    #[doc = "Bit 3 - USB D- tx value in test"]
    #[inline(always)]
    pub fn tx_dm(&mut self) -> TxDmW<'_, TestSpec> {
        TxDmW::new(self, 3)
    }
}
#[doc = "USB_DEVICE_TEST_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`test::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`test::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TestSpec;
impl crate::RegisterSpec for TestSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`test::R`](R) reader structure"]
impl crate::Readable for TestSpec {}
#[doc = "`write(|w| ..)` method takes [`test::W`](W) writer structure"]
impl crate::Writable for TestSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets TEST to value 0"]
impl crate::Resettable for TestSpec {}
