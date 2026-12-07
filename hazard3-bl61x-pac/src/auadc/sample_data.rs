#[doc = "Register `sample_data` reader"]
pub type R = crate::R<SampleDataSpec>;
#[doc = "Register `sample_data` writer"]
pub type W = crate::W<SampleDataSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "Analog-to-Digital Converter sample output\n\nYou can [`read`](crate::Reg::read) this register and get [`sample_data::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`sample_data::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SampleDataSpec;
impl crate::RegisterSpec for SampleDataSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`sample_data::R`](R) reader structure"]
impl crate::Readable for SampleDataSpec {}
#[doc = "`write(|w| ..)` method takes [`sample_data::W`](W) writer structure"]
impl crate::Writable for SampleDataSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets sample_data to value 0"]
impl crate::Resettable for SampleDataSpec {}
