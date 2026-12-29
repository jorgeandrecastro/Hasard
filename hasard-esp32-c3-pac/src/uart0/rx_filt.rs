#[doc = "Register `RX_FILT` reader"]
pub type R = crate::R<RxFiltSpec>;
#[doc = "Register `RX_FILT` writer"]
pub type W = crate::W<RxFiltSpec>;
#[doc = "Field `GLITCH_FILT` reader - when input pulse width is lower than this value, the pulse is ignored."]
pub type GlitchFiltR = crate::FieldReader;
#[doc = "Field `GLITCH_FILT` writer - when input pulse width is lower than this value, the pulse is ignored."]
pub type GlitchFiltW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `GLITCH_FILT_EN` reader - Set this bit to enable Rx signal filter."]
pub type GlitchFiltEnR = crate::BitReader;
#[doc = "Field `GLITCH_FILT_EN` writer - Set this bit to enable Rx signal filter."]
pub type GlitchFiltEnW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:7 - when input pulse width is lower than this value, the pulse is ignored."]
    #[inline(always)]
    pub fn glitch_filt(&self) -> GlitchFiltR {
        GlitchFiltR::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bit 8 - Set this bit to enable Rx signal filter."]
    #[inline(always)]
    pub fn glitch_filt_en(&self) -> GlitchFiltEnR {
        GlitchFiltEnR::new(((self.bits >> 8) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:7 - when input pulse width is lower than this value, the pulse is ignored."]
    #[inline(always)]
    pub fn glitch_filt(&mut self) -> GlitchFiltW<'_, RxFiltSpec> {
        GlitchFiltW::new(self, 0)
    }
    #[doc = "Bit 8 - Set this bit to enable Rx signal filter."]
    #[inline(always)]
    pub fn glitch_filt_en(&mut self) -> GlitchFiltEnW<'_, RxFiltSpec> {
        GlitchFiltEnW::new(self, 8)
    }
}
#[doc = "Rx Filter configuration\n\nYou can [`read`](crate::Reg::read) this register and get [`rx_filt::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rx_filt::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RxFiltSpec;
impl crate::RegisterSpec for RxFiltSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rx_filt::R`](R) reader structure"]
impl crate::Readable for RxFiltSpec {}
#[doc = "`write(|w| ..)` method takes [`rx_filt::W`](W) writer structure"]
impl crate::Writable for RxFiltSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets RX_FILT to value 0x08"]
impl crate::Resettable for RxFiltSpec {
    const RESET_VALUE: u32 = 0x08;
}
