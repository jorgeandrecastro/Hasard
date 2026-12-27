#[doc = "Register `data` reader"]
pub type R = crate::R<DataSpec>;
#[doc = "Register `data` writer"]
pub type W = crate::W<DataSpec>;
#[doc = "Field `saradc_adc_data` reader - "]
pub type SaradcAdcDataR = crate::FieldReader<u16>;
#[doc = "Field `saradc_adc_data` writer - "]
pub type SaradcAdcDataW<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
impl R {
    #[doc = "Bits 0:15"]
    #[inline(always)]
    pub fn saradc_adc_data(&self) -> SaradcAdcDataR {
        SaradcAdcDataR::new((self.bits & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15"]
    #[inline(always)]
    pub fn saradc_adc_data(&mut self) -> SaradcAdcDataW<'_, DataSpec> {
        SaradcAdcDataW::new(self, 0)
    }
}
#[doc = "data register\n\nYou can [`read`](crate::Reg::read) this register and get [`data::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`data::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DataSpec;
impl crate::RegisterSpec for DataSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`data::R`](R) reader structure"]
impl crate::Readable for DataSpec {}
#[doc = "`write(|w| ..)` method takes [`data::W`](W) writer structure"]
impl crate::Writable for DataSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets data to value 0"]
impl crate::Resettable for DataSpec {}
