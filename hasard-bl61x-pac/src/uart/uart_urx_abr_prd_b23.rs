#[doc = "Register `uart_urx_abr_prd_b23` reader"]
pub type R = crate::R<UartUrxAbrPrdB23Spec>;
#[doc = "Register `uart_urx_abr_prd_b23` writer"]
pub type W = crate::W<UartUrxAbrPrdB23Spec>;
#[doc = "Field `uart_sts_urx_abr_prd_bit2` reader - "]
pub type UartStsUrxAbrPrdBit2R = crate::FieldReader<u16>;
#[doc = "Field `uart_sts_urx_abr_prd_bit2` writer - "]
pub type UartStsUrxAbrPrdBit2W<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
#[doc = "Field `uart_sts_urx_abr_prd_bit3` reader - "]
pub type UartStsUrxAbrPrdBit3R = crate::FieldReader<u16>;
#[doc = "Field `uart_sts_urx_abr_prd_bit3` writer - "]
pub type UartStsUrxAbrPrdBit3W<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
impl R {
    #[doc = "Bits 0:15"]
    #[inline(always)]
    pub fn uart_sts_urx_abr_prd_bit2(&self) -> UartStsUrxAbrPrdBit2R {
        UartStsUrxAbrPrdBit2R::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31"]
    #[inline(always)]
    pub fn uart_sts_urx_abr_prd_bit3(&self) -> UartStsUrxAbrPrdBit3R {
        UartStsUrxAbrPrdBit3R::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15"]
    #[inline(always)]
    pub fn uart_sts_urx_abr_prd_bit2(&mut self) -> UartStsUrxAbrPrdBit2W<'_, UartUrxAbrPrdB23Spec> {
        UartStsUrxAbrPrdBit2W::new(self, 0)
    }
    #[doc = "Bits 16:31"]
    #[inline(always)]
    pub fn uart_sts_urx_abr_prd_bit3(&mut self) -> UartStsUrxAbrPrdBit3W<'_, UartUrxAbrPrdB23Spec> {
        UartStsUrxAbrPrdBit3W::new(self, 16)
    }
}
#[doc = "uart_urx_abr_prd_b23 (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`uart_urx_abr_prd_b23::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`uart_urx_abr_prd_b23::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct UartUrxAbrPrdB23Spec;
impl crate::RegisterSpec for UartUrxAbrPrdB23Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`uart_urx_abr_prd_b23::R`](R) reader structure"]
impl crate::Readable for UartUrxAbrPrdB23Spec {}
#[doc = "`write(|w| ..)` method takes [`uart_urx_abr_prd_b23::W`](W) writer structure"]
impl crate::Writable for UartUrxAbrPrdB23Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets uart_urx_abr_prd_b23 to value 0"]
impl crate::Resettable for UartUrxAbrPrdB23Spec {}
