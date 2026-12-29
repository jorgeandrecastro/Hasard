#[doc = "Register `IBUS_PMS_TBL_LOCK` reader"]
pub type R = crate::R<IbusPmsTblLockSpec>;
#[doc = "Register `IBUS_PMS_TBL_LOCK` writer"]
pub type W = crate::W<IbusPmsTblLockSpec>;
#[doc = "Field `IBUS_PMS_LOCK` reader - The bit is used to configure the ibus permission control section boundary0"]
pub type IbusPmsLockR = crate::BitReader;
#[doc = "Field `IBUS_PMS_LOCK` writer - The bit is used to configure the ibus permission control section boundary0"]
pub type IbusPmsLockW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - The bit is used to configure the ibus permission control section boundary0"]
    #[inline(always)]
    pub fn ibus_pms_lock(&self) -> IbusPmsLockR {
        IbusPmsLockR::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - The bit is used to configure the ibus permission control section boundary0"]
    #[inline(always)]
    pub fn ibus_pms_lock(&mut self) -> IbusPmsLockW<'_, IbusPmsTblLockSpec> {
        IbusPmsLockW::new(self, 0)
    }
}
#[doc = "This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`ibus_pms_tbl_lock::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ibus_pms_tbl_lock::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IbusPmsTblLockSpec;
impl crate::RegisterSpec for IbusPmsTblLockSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ibus_pms_tbl_lock::R`](R) reader structure"]
impl crate::Readable for IbusPmsTblLockSpec {}
#[doc = "`write(|w| ..)` method takes [`ibus_pms_tbl_lock::W`](W) writer structure"]
impl crate::Writable for IbusPmsTblLockSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets IBUS_PMS_TBL_LOCK to value 0"]
impl crate::Resettable for IbusPmsTblLockSpec {}
