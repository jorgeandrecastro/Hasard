#[doc = "Register `tzc_sf_tzsrg_r0` reader"]
pub type R = crate::R<TzcSfTzsrgR0Spec>;
#[doc = "Register `tzc_sf_tzsrg_r0` writer"]
pub type W = crate::W<TzcSfTzsrgR0Spec>;
#[doc = "Field `tzc_sf_tzsrg_r0_end` reader - "]
pub type TzcSfTzsrgR0EndR = crate::FieldReader<u16>;
#[doc = "Field `tzc_sf_tzsrg_r0_end` writer - "]
pub type TzcSfTzsrgR0EndW<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
#[doc = "Field `tzc_sf_tzsrg_r0_start` reader - "]
pub type TzcSfTzsrgR0StartR = crate::FieldReader<u16>;
#[doc = "Field `tzc_sf_tzsrg_r0_start` writer - "]
pub type TzcSfTzsrgR0StartW<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
impl R {
    #[doc = "Bits 0:15"]
    #[inline(always)]
    pub fn tzc_sf_tzsrg_r0_end(&self) -> TzcSfTzsrgR0EndR {
        TzcSfTzsrgR0EndR::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31"]
    #[inline(always)]
    pub fn tzc_sf_tzsrg_r0_start(&self) -> TzcSfTzsrgR0StartR {
        TzcSfTzsrgR0StartR::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15"]
    #[inline(always)]
    pub fn tzc_sf_tzsrg_r0_end(&mut self) -> TzcSfTzsrgR0EndW<'_, TzcSfTzsrgR0Spec> {
        TzcSfTzsrgR0EndW::new(self, 0)
    }
    #[doc = "Bits 16:31"]
    #[inline(always)]
    pub fn tzc_sf_tzsrg_r0_start(&mut self) -> TzcSfTzsrgR0StartW<'_, TzcSfTzsrgR0Spec> {
        TzcSfTzsrgR0StartW::new(self, 16)
    }
}
#[doc = "tzc_sf_tzsrg_r0 register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_sf_tzsrg_r0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_sf_tzsrg_r0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TzcSfTzsrgR0Spec;
impl crate::RegisterSpec for TzcSfTzsrgR0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`tzc_sf_tzsrg_r0::R`](R) reader structure"]
impl crate::Readable for TzcSfTzsrgR0Spec {}
#[doc = "`write(|w| ..)` method takes [`tzc_sf_tzsrg_r0::W`](W) writer structure"]
impl crate::Writable for TzcSfTzsrgR0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets tzc_sf_tzsrg_r0 to value 0xffff"]
impl crate::Resettable for TzcSfTzsrgR0Spec {
    const RESET_VALUE: u32 = 0xffff;
}
