#[doc = "Register `SWFC_CONF1` reader"]
pub type R = crate::R<SwfcConf1Spec>;
#[doc = "Register `SWFC_CONF1` writer"]
pub type W = crate::W<SwfcConf1Spec>;
#[doc = "Field `XON_THRESHOLD` reader - When the data amount in Rx-FIFO is less than this register value with uart_sw_flow_con_en set to 1, it will send a Xon char."]
pub type XonThresholdR = crate::FieldReader<u16>;
#[doc = "Field `XON_THRESHOLD` writer - When the data amount in Rx-FIFO is less than this register value with uart_sw_flow_con_en set to 1, it will send a Xon char."]
pub type XonThresholdW<'a, REG> = crate::FieldWriter<'a, REG, 9, u16>;
#[doc = "Field `XON_CHAR` reader - This register stores the Xon flow control char."]
pub type XonCharR = crate::FieldReader;
#[doc = "Field `XON_CHAR` writer - This register stores the Xon flow control char."]
pub type XonCharW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
impl R {
    #[doc = "Bits 0:8 - When the data amount in Rx-FIFO is less than this register value with uart_sw_flow_con_en set to 1, it will send a Xon char."]
    #[inline(always)]
    pub fn xon_threshold(&self) -> XonThresholdR {
        XonThresholdR::new((self.bits & 0x01ff) as u16)
    }
    #[doc = "Bits 9:16 - This register stores the Xon flow control char."]
    #[inline(always)]
    pub fn xon_char(&self) -> XonCharR {
        XonCharR::new(((self.bits >> 9) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:8 - When the data amount in Rx-FIFO is less than this register value with uart_sw_flow_con_en set to 1, it will send a Xon char."]
    #[inline(always)]
    pub fn xon_threshold(&mut self) -> XonThresholdW<'_, SwfcConf1Spec> {
        XonThresholdW::new(self, 0)
    }
    #[doc = "Bits 9:16 - This register stores the Xon flow control char."]
    #[inline(always)]
    pub fn xon_char(&mut self) -> XonCharW<'_, SwfcConf1Spec> {
        XonCharW::new(self, 9)
    }
}
#[doc = "Software flow-control character configuration\n\nYou can [`read`](crate::Reg::read) this register and get [`swfc_conf1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`swfc_conf1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SwfcConf1Spec;
impl crate::RegisterSpec for SwfcConf1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`swfc_conf1::R`](R) reader structure"]
impl crate::Readable for SwfcConf1Spec {}
#[doc = "`write(|w| ..)` method takes [`swfc_conf1::W`](W) writer structure"]
impl crate::Writable for SwfcConf1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets SWFC_CONF1 to value 0x2200"]
impl crate::Resettable for SwfcConf1Spec {
    const RESET_VALUE: u32 = 0x2200;
}
