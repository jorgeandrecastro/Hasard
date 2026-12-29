#[doc = "Register `UART_INTR_MAP` reader"]
pub type R = crate::R<UartIntrMapSpec>;
#[doc = "Register `UART_INTR_MAP` writer"]
pub type W = crate::W<UartIntrMapSpec>;
#[doc = "Field `UART_INTR_MAP` reader - reg_core0_uart_intr_map"]
pub type UartIntrMapR = crate::FieldReader;
#[doc = "Field `UART_INTR_MAP` writer - reg_core0_uart_intr_map"]
pub type UartIntrMapW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
impl R {
    #[doc = "Bits 0:4 - reg_core0_uart_intr_map"]
    #[inline(always)]
    pub fn uart_intr_map(&self) -> UartIntrMapR {
        UartIntrMapR::new((self.bits & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:4 - reg_core0_uart_intr_map"]
    #[inline(always)]
    pub fn uart_intr_map(&mut self) -> UartIntrMapW<'_, UartIntrMapSpec> {
        UartIntrMapW::new(self, 0)
    }
}
#[doc = "i2s1 intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`uart_intr_map::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`uart_intr_map::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct UartIntrMapSpec;
impl crate::RegisterSpec for UartIntrMapSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`uart_intr_map::R`](R) reader structure"]
impl crate::Readable for UartIntrMapSpec {}
#[doc = "`write(|w| ..)` method takes [`uart_intr_map::W`](W) writer structure"]
impl crate::Writable for UartIntrMapSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets UART_INTR_MAP to value 0"]
impl crate::Resettable for UartIntrMapSpec {}
