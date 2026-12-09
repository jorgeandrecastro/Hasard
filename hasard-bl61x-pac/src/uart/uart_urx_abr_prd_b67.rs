#[doc = "Register `uart_urx_abr_prd_b67` reader"]
pub type R = crate::R<UartUrxAbrPrdB67Spec>;
#[doc = "Register `uart_urx_abr_prd_b67` writer"]
pub type W = crate::W<UartUrxAbrPrdB67Spec>;
#[doc = "Field `uart_sts_urx_abr_prd_bit6` reader - "]
pub type UartStsUrxAbrPrdBit6R = crate::FieldReader<u16>;
#[doc = "Field `uart_sts_urx_abr_prd_bit6` writer - "]
pub type UartStsUrxAbrPrdBit6W<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
#[doc = "Field `uart_sts_urx_abr_prd_bit7` reader - "]
pub type UartStsUrxAbrPrdBit7R = crate::FieldReader<u16>;
#[doc = "Field `uart_sts_urx_abr_prd_bit7` writer - "]
pub type UartStsUrxAbrPrdBit7W<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
impl R {
    #[doc = "Bits 0:15"]
    #[inline(always)]
    pub fn uart_sts_urx_abr_prd_bit6(&self) -> UartStsUrxAbrPrdBit6R {
        UartStsUrxAbrPrdBit6R::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31"]
    #[inline(always)]
    pub fn uart_sts_urx_abr_prd_bit7(&self) -> UartStsUrxAbrPrdBit7R {
        UartStsUrxAbrPrdBit7R::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15"]
    #[inline(always)]
    pub fn uart_sts_urx_abr_prd_bit6(&mut self) -> UartStsUrxAbrPrdBit6W<'_, UartUrxAbrPrdB67Spec> {
        UartStsUrxAbrPrdBit6W::new(self, 0)
    }
    #[doc = "Bits 16:31"]
    #[inline(always)]
    pub fn uart_sts_urx_abr_prd_bit7(&mut self) -> UartStsUrxAbrPrdBit7W<'_, UartUrxAbrPrdB67Spec> {
        UartStsUrxAbrPrdBit7W::new(self, 16)
    }
}
#[doc = "uart_urx_abr_prd_b67 (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`uart_urx_abr_prd_b67::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`uart_urx_abr_prd_b67::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct UartUrxAbrPrdB67Spec;
impl crate::RegisterSpec for UartUrxAbrPrdB67Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`uart_urx_abr_prd_b67::R`](R) reader structure"]
impl crate::Readable for UartUrxAbrPrdB67Spec {}
#[doc = "`write(|w| ..)` method takes [`uart_urx_abr_prd_b67::W`](W) writer structure"]
impl crate::Writable for UartUrxAbrPrdB67Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets uart_urx_abr_prd_b67 to value 0"]
impl crate::Resettable for UartUrxAbrPrdB67Spec {}
