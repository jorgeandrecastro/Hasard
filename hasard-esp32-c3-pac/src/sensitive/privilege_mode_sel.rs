#[doc = "Register `PRIVILEGE_MODE_SEL` reader"]
pub type R = crate::R<PrivilegeModeSelSpec>;
#[doc = "Register `PRIVILEGE_MODE_SEL` writer"]
pub type W = crate::W<PrivilegeModeSelSpec>;
#[doc = "Field `PRIVILEGE_MODE_SEL` reader - privilege_mode_sel"]
pub type PrivilegeModeSelR = crate::BitReader;
#[doc = "Field `PRIVILEGE_MODE_SEL` writer - privilege_mode_sel"]
pub type PrivilegeModeSelW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - privilege_mode_sel"]
    #[inline(always)]
    pub fn privilege_mode_sel(&self) -> PrivilegeModeSelR {
        PrivilegeModeSelR::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - privilege_mode_sel"]
    #[inline(always)]
    pub fn privilege_mode_sel(&mut self) -> PrivilegeModeSelW<'_, PrivilegeModeSelSpec> {
        PrivilegeModeSelW::new(self, 0)
    }
}
#[doc = "SENSITIVE_PRIVILEGE_MODE_SEL_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`privilege_mode_sel::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`privilege_mode_sel::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PrivilegeModeSelSpec;
impl crate::RegisterSpec for PrivilegeModeSelSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`privilege_mode_sel::R`](R) reader structure"]
impl crate::Readable for PrivilegeModeSelSpec {}
#[doc = "`write(|w| ..)` method takes [`privilege_mode_sel::W`](W) writer structure"]
impl crate::Writable for PrivilegeModeSelSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets PRIVILEGE_MODE_SEL to value 0"]
impl crate::Resettable for PrivilegeModeSelSpec {}
