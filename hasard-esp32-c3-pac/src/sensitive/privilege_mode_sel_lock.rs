#[doc = "Register `PRIVILEGE_MODE_SEL_LOCK` reader"]
pub type R = crate::R<PrivilegeModeSelLockSpec>;
#[doc = "Register `PRIVILEGE_MODE_SEL_LOCK` writer"]
pub type W = crate::W<PrivilegeModeSelLockSpec>;
#[doc = "Field `PRIVILEGE_MODE_SEL_LOCK` reader - privilege_mode_sel_lock"]
pub type PrivilegeModeSelLockR = crate::BitReader;
#[doc = "Field `PRIVILEGE_MODE_SEL_LOCK` writer - privilege_mode_sel_lock"]
pub type PrivilegeModeSelLockW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - privilege_mode_sel_lock"]
    #[inline(always)]
    pub fn privilege_mode_sel_lock(&self) -> PrivilegeModeSelLockR {
        PrivilegeModeSelLockR::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - privilege_mode_sel_lock"]
    #[inline(always)]
    pub fn privilege_mode_sel_lock(&mut self) -> PrivilegeModeSelLockW<'_, PrivilegeModeSelLockSpec> {
        PrivilegeModeSelLockW::new(self, 0)
    }
}
#[doc = "SENSITIVE_PRIVILEGE_MODE_SEL_LOCK_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`privilege_mode_sel_lock::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`privilege_mode_sel_lock::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PrivilegeModeSelLockSpec;
impl crate::RegisterSpec for PrivilegeModeSelLockSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`privilege_mode_sel_lock::R`](R) reader structure"]
impl crate::Readable for PrivilegeModeSelLockSpec {}
#[doc = "`write(|w| ..)` method takes [`privilege_mode_sel_lock::W`](W) writer structure"]
impl crate::Writable for PrivilegeModeSelLockSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets PRIVILEGE_MODE_SEL_LOCK to value 0"]
impl crate::Resettable for PrivilegeModeSelLockSpec {}
