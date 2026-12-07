#[doc = "Register `uart_urx_abr_prd_b45` reader"]
pub type R = crate::R<UartUrxAbrPrdB45Spec>;
#[doc = "Register `uart_urx_abr_prd_b45` writer"]
pub type W = crate::W<UartUrxAbrPrdB45Spec>;
#[doc = "Field `uart_sts_urx_abr_prd_bit4` reader - "]
pub type UartStsUrxAbrPrdBit4R = crate::FieldReader<u16>;
#[doc = "Field `uart_sts_urx_abr_prd_bit4` writer - "]
pub type UartStsUrxAbrPrdBit4W<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
#[doc = "Field `uart_sts_urx_abr_prd_bit5` reader - "]
pub type UartStsUrxAbrPrdBit5R = crate::FieldReader<u16>;
#[doc = "Field `uart_sts_urx_abr_prd_bit5` writer - "]
pub type UartStsUrxAbrPrdBit5W<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
impl R {
    #[doc = "Bits 0:15"]
    #[inline(always)]
    pub fn uart_sts_urx_abr_prd_bit4(&self) -> UartStsUrxAbrPrdBit4R {
        UartStsUrxAbrPrdBit4R::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31"]
    #[inline(always)]
    pub fn uart_sts_urx_abr_prd_bit5(&self) -> UartStsUrxAbrPrdBit5R {
        UartStsUrxAbrPrdBit5R::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15"]
    #[inline(always)]
    pub fn uart_sts_urx_abr_prd_bit4(&mut self) -> UartStsUrxAbrPrdBit4W<'_, UartUrxAbrPrdB45Spec> {
        UartStsUrxAbrPrdBit4W::new(self, 0)
    }
    #[doc = "Bits 16:31"]
    #[inline(always)]
    pub fn uart_sts_urx_abr_prd_bit5(&mut self) -> UartStsUrxAbrPrdBit5W<'_, UartUrxAbrPrdB45Spec> {
        UartStsUrxAbrPrdBit5W::new(self, 16)
    }
}
#[doc = "uart_urx_abr_prd_b45 (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`uart_urx_abr_prd_b45::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`uart_urx_abr_prd_b45::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct UartUrxAbrPrdB45Spec;
impl crate::RegisterSpec for UartUrxAbrPrdB45Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`uart_urx_abr_prd_b45::R`](R) reader structure"]
impl crate::Readable for UartUrxAbrPrdB45Spec {}
#[doc = "`write(|w| ..)` method takes [`uart_urx_abr_prd_b45::W`](W) writer structure"]
impl crate::Writable for UartUrxAbrPrdB45Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets uart_urx_abr_prd_b45 to value 0"]
impl crate::Resettable for UartUrxAbrPrdB45Spec {}
