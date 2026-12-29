#[doc = "Register `SDIO_SELECT` reader"]
pub type R = crate::R<SdioSelectSpec>;
#[doc = "Register `SDIO_SELECT` writer"]
pub type W = crate::W<SdioSelectSpec>;
#[doc = "Field `SDIO_SEL` reader - GPIO sdio select register"]
pub type SdioSelR = crate::FieldReader;
#[doc = "Field `SDIO_SEL` writer - GPIO sdio select register"]
pub type SdioSelW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
impl R {
    #[doc = "Bits 0:7 - GPIO sdio select register"]
    #[inline(always)]
    pub fn sdio_sel(&self) -> SdioSelR {
        SdioSelR::new((self.bits & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7 - GPIO sdio select register"]
    #[inline(always)]
    pub fn sdio_sel(&mut self) -> SdioSelW<'_, SdioSelectSpec> {
        SdioSelW::new(self, 0)
    }
}
#[doc = "GPIO sdio select register\n\nYou can [`read`](crate::Reg::read) this register and get [`sdio_select::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`sdio_select::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SdioSelectSpec;
impl crate::RegisterSpec for SdioSelectSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`sdio_select::R`](R) reader structure"]
impl crate::Readable for SdioSelectSpec {}
#[doc = "`write(|w| ..)` method takes [`sdio_select::W`](W) writer structure"]
impl crate::Writable for SdioSelectSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets SDIO_SELECT to value 0"]
impl crate::Resettable for SdioSelectSpec {}
