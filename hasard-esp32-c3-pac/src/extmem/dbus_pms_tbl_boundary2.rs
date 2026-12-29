#[doc = "Register `DBUS_PMS_TBL_BOUNDARY2` reader"]
pub type R = crate::R<DbusPmsTblBoundary2Spec>;
#[doc = "Register `DBUS_PMS_TBL_BOUNDARY2` writer"]
pub type W = crate::W<DbusPmsTblBoundary2Spec>;
#[doc = "Field `DBUS_PMS_BOUNDARY2` reader - The bit is used to configure the dbus permission control section boundary2"]
pub type DbusPmsBoundary2R = crate::FieldReader<u16>;
#[doc = "Field `DBUS_PMS_BOUNDARY2` writer - The bit is used to configure the dbus permission control section boundary2"]
pub type DbusPmsBoundary2W<'a, REG> = crate::FieldWriter<'a, REG, 12, u16>;
impl R {
    #[doc = "Bits 0:11 - The bit is used to configure the dbus permission control section boundary2"]
    #[inline(always)]
    pub fn dbus_pms_boundary2(&self) -> DbusPmsBoundary2R {
        DbusPmsBoundary2R::new((self.bits & 0x0fff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:11 - The bit is used to configure the dbus permission control section boundary2"]
    #[inline(always)]
    pub fn dbus_pms_boundary2(&mut self) -> DbusPmsBoundary2W<'_, DbusPmsTblBoundary2Spec> {
        DbusPmsBoundary2W::new(self, 0)
    }
}
#[doc = "This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`dbus_pms_tbl_boundary2::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dbus_pms_tbl_boundary2::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DbusPmsTblBoundary2Spec;
impl crate::RegisterSpec for DbusPmsTblBoundary2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dbus_pms_tbl_boundary2::R`](R) reader structure"]
impl crate::Readable for DbusPmsTblBoundary2Spec {}
#[doc = "`write(|w| ..)` method takes [`dbus_pms_tbl_boundary2::W`](W) writer structure"]
impl crate::Writable for DbusPmsTblBoundary2Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DBUS_PMS_TBL_BOUNDARY2 to value 0x0800"]
impl crate::Resettable for DbusPmsTblBoundary2Spec {
    const RESET_VALUE: u32 = 0x0800;
}
