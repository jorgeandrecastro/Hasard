#[doc = "Register `T0UPDATE` reader"]
pub type R = crate::R<T0updateSpec>;
#[doc = "Register `T0UPDATE` writer"]
pub type W = crate::W<T0updateSpec>;
#[doc = "Field `UPDATE` reader - t0_update"]
pub type UpdateR = crate::BitReader;
#[doc = "Field `UPDATE` writer - t0_update"]
pub type UpdateW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 31 - t0_update"]
    #[inline(always)]
    pub fn update(&self) -> UpdateR {
        UpdateR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 31 - t0_update"]
    #[inline(always)]
    pub fn update(&mut self) -> UpdateW<'_, T0updateSpec> {
        UpdateW::new(self, 31)
    }
}
#[doc = "TIMG_T0UPDATE_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`t0update::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`t0update::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct T0updateSpec;
impl crate::RegisterSpec for T0updateSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`t0update::R`](R) reader structure"]
impl crate::Readable for T0updateSpec {}
#[doc = "`write(|w| ..)` method takes [`t0update::W`](W) writer structure"]
impl crate::Writable for T0updateSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets T0UPDATE to value 0"]
impl crate::Resettable for T0updateSpec {}
