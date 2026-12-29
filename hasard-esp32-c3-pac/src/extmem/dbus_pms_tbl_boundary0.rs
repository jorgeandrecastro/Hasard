#[doc = "Register `DBUS_PMS_TBL_BOUNDARY0` reader"]
pub type R = crate::R<DbusPmsTblBoundary0Spec>;
#[doc = "Register `DBUS_PMS_TBL_BOUNDARY0` writer"]
pub type W = crate::W<DbusPmsTblBoundary0Spec>;
#[doc = "Field `DBUS_PMS_BOUNDARY0` reader - The bit is used to configure the dbus permission control section boundary0"]
pub type DbusPmsBoundary0R = crate::FieldReader<u16>;
#[doc = "Field `DBUS_PMS_BOUNDARY0` writer - The bit is used to configure the dbus permission control section boundary0"]
pub type DbusPmsBoundary0W<'a, REG> = crate::FieldWriter<'a, REG, 12, u16>;
impl R {
    #[doc = "Bits 0:11 - The bit is used to configure the dbus permission control section boundary0"]
    #[inline(always)]
    pub fn dbus_pms_boundary0(&self) -> DbusPmsBoundary0R {
        DbusPmsBoundary0R::new((self.bits & 0x0fff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:11 - The bit is used to configure the dbus permission control section boundary0"]
    #[inline(always)]
    pub fn dbus_pms_boundary0(&mut self) -> DbusPmsBoundary0W<'_, DbusPmsTblBoundary0Spec> {
        DbusPmsBoundary0W::new(self, 0)
    }
}
#[doc = "This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`dbus_pms_tbl_boundary0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dbus_pms_tbl_boundary0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DbusPmsTblBoundary0Spec;
impl crate::RegisterSpec for DbusPmsTblBoundary0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dbus_pms_tbl_boundary0::R`](R) reader structure"]
impl crate::Readable for DbusPmsTblBoundary0Spec {}
#[doc = "`write(|w| ..)` method takes [`dbus_pms_tbl_boundary0::W`](W) writer structure"]
impl crate::Writable for DbusPmsTblBoundary0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DBUS_PMS_TBL_BOUNDARY0 to value 0"]
impl crate::Resettable for DbusPmsTblBoundary0Spec {}
