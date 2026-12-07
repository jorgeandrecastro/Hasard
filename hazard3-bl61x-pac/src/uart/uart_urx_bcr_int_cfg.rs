#[doc = "Register `uart_urx_bcr_int_cfg` reader"]
pub type R = crate::R<UartUrxBcrIntCfgSpec>;
#[doc = "Register `uart_urx_bcr_int_cfg` writer"]
pub type W = crate::W<UartUrxBcrIntCfgSpec>;
#[doc = "Field `uart_cr_urx_bcr_value` reader - "]
pub type UartCrUrxBcrValueR = crate::FieldReader<u16>;
#[doc = "Field `uart_cr_urx_bcr_value` writer - "]
pub type UartCrUrxBcrValueW<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
#[doc = "Field `uart_sts_urx_bcr_count` reader - "]
pub type UartStsUrxBcrCountR = crate::FieldReader<u16>;
#[doc = "Field `uart_sts_urx_bcr_count` writer - "]
pub type UartStsUrxBcrCountW<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
impl R {
    #[doc = "Bits 0:15"]
    #[inline(always)]
    pub fn uart_cr_urx_bcr_value(&self) -> UartCrUrxBcrValueR {
        UartCrUrxBcrValueR::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31"]
    #[inline(always)]
    pub fn uart_sts_urx_bcr_count(&self) -> UartStsUrxBcrCountR {
        UartStsUrxBcrCountR::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15"]
    #[inline(always)]
    pub fn uart_cr_urx_bcr_value(&mut self) -> UartCrUrxBcrValueW<'_, UartUrxBcrIntCfgSpec> {
        UartCrUrxBcrValueW::new(self, 0)
    }
    #[doc = "Bits 16:31"]
    #[inline(always)]
    pub fn uart_sts_urx_bcr_count(&mut self) -> UartStsUrxBcrCountW<'_, UartUrxBcrIntCfgSpec> {
        UartStsUrxBcrCountW::new(self, 16)
    }
}
#[doc = "uart_urx_bcr_int_cfg (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`uart_urx_bcr_int_cfg::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`uart_urx_bcr_int_cfg::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct UartUrxBcrIntCfgSpec;
impl crate::RegisterSpec for UartUrxBcrIntCfgSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`uart_urx_bcr_int_cfg::R`](R) reader structure"]
impl crate::Readable for UartUrxBcrIntCfgSpec {}
#[doc = "`write(|w| ..)` method takes [`uart_urx_bcr_int_cfg::W`](W) writer structure"]
impl crate::Writable for UartUrxBcrIntCfgSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets uart_urx_bcr_int_cfg to value 0"]
impl crate::Resettable for UartUrxBcrIntCfgSpec {}
