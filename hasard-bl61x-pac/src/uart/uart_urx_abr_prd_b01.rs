#[doc = "Register `uart_urx_abr_prd_b01` reader"]
pub type R = crate::R<UartUrxAbrPrdB01Spec>;
#[doc = "Register `uart_urx_abr_prd_b01` writer"]
pub type W = crate::W<UartUrxAbrPrdB01Spec>;
#[doc = "Field `uart_sts_urx_abr_prd_bit0` reader - "]
pub type UartStsUrxAbrPrdBit0R = crate::FieldReader<u16>;
#[doc = "Field `uart_sts_urx_abr_prd_bit0` writer - "]
pub type UartStsUrxAbrPrdBit0W<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
#[doc = "Field `uart_sts_urx_abr_prd_bit1` reader - "]
pub type UartStsUrxAbrPrdBit1R = crate::FieldReader<u16>;
#[doc = "Field `uart_sts_urx_abr_prd_bit1` writer - "]
pub type UartStsUrxAbrPrdBit1W<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
impl R {
    #[doc = "Bits 0:15"]
    #[inline(always)]
    pub fn uart_sts_urx_abr_prd_bit0(&self) -> UartStsUrxAbrPrdBit0R {
        UartStsUrxAbrPrdBit0R::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31"]
    #[inline(always)]
    pub fn uart_sts_urx_abr_prd_bit1(&self) -> UartStsUrxAbrPrdBit1R {
        UartStsUrxAbrPrdBit1R::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15"]
    #[inline(always)]
    pub fn uart_sts_urx_abr_prd_bit0(&mut self) -> UartStsUrxAbrPrdBit0W<'_, UartUrxAbrPrdB01Spec> {
        UartStsUrxAbrPrdBit0W::new(self, 0)
    }
    #[doc = "Bits 16:31"]
    #[inline(always)]
    pub fn uart_sts_urx_abr_prd_bit1(&mut self) -> UartStsUrxAbrPrdBit1W<'_, UartUrxAbrPrdB01Spec> {
        UartStsUrxAbrPrdBit1W::new(self, 16)
    }
}
#[doc = "uart_urx_abr_prd_b01 (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`uart_urx_abr_prd_b01::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`uart_urx_abr_prd_b01::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct UartUrxAbrPrdB01Spec;
impl crate::RegisterSpec for UartUrxAbrPrdB01Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`uart_urx_abr_prd_b01::R`](R) reader structure"]
impl crate::Readable for UartUrxAbrPrdB01Spec {}
#[doc = "`write(|w| ..)` method takes [`uart_urx_abr_prd_b01::W`](W) writer structure"]
impl crate::Writable for UartUrxAbrPrdB01Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets uart_urx_abr_prd_b01 to value 0"]
impl crate::Resettable for UartUrxAbrPrdB01Spec {}
