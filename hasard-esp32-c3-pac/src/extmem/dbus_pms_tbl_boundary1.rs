#[doc = "Register `DBUS_PMS_TBL_BOUNDARY1` reader"]
pub type R = crate::R<DbusPmsTblBoundary1Spec>;
#[doc = "Register `DBUS_PMS_TBL_BOUNDARY1` writer"]
pub type W = crate::W<DbusPmsTblBoundary1Spec>;
#[doc = "Field `DBUS_PMS_BOUNDARY1` reader - The bit is used to configure the dbus permission control section boundary1"]
pub type DbusPmsBoundary1R = crate::FieldReader<u16>;
#[doc = "Field `DBUS_PMS_BOUNDARY1` writer - The bit is used to configure the dbus permission control section boundary1"]
pub type DbusPmsBoundary1W<'a, REG> = crate::FieldWriter<'a, REG, 12, u16>;
impl R {
    #[doc = "Bits 0:11 - The bit is used to configure the dbus permission control section boundary1"]
    #[inline(always)]
    pub fn dbus_pms_boundary1(&self) -> DbusPmsBoundary1R {
        DbusPmsBoundary1R::new((self.bits & 0x0fff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:11 - The bit is used to configure the dbus permission control section boundary1"]
    #[inline(always)]
    pub fn dbus_pms_boundary1(&mut self) -> DbusPmsBoundary1W<'_, DbusPmsTblBoundary1Spec> {
        DbusPmsBoundary1W::new(self, 0)
    }
}
#[doc = "This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`dbus_pms_tbl_boundary1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dbus_pms_tbl_boundary1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DbusPmsTblBoundary1Spec;
impl crate::RegisterSpec for DbusPmsTblBoundary1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dbus_pms_tbl_boundary1::R`](R) reader structure"]
impl crate::Readable for DbusPmsTblBoundary1Spec {}
#[doc = "`write(|w| ..)` method takes [`dbus_pms_tbl_boundary1::W`](W) writer structure"]
impl crate::Writable for DbusPmsTblBoundary1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DBUS_PMS_TBL_BOUNDARY1 to value 0x0800"]
impl crate::Resettable for DbusPmsTblBoundary1Spec {
    const RESET_VALUE: u32 = 0x0800;
}
