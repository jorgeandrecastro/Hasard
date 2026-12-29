#[doc = "Register `IBUS_PMS_TBL_BOUNDARY2` reader"]
pub type R = crate::R<IbusPmsTblBoundary2Spec>;
#[doc = "Register `IBUS_PMS_TBL_BOUNDARY2` writer"]
pub type W = crate::W<IbusPmsTblBoundary2Spec>;
#[doc = "Field `IBUS_PMS_BOUNDARY2` reader - The bit is used to configure the ibus permission control section boundary2"]
pub type IbusPmsBoundary2R = crate::FieldReader<u16>;
#[doc = "Field `IBUS_PMS_BOUNDARY2` writer - The bit is used to configure the ibus permission control section boundary2"]
pub type IbusPmsBoundary2W<'a, REG> = crate::FieldWriter<'a, REG, 12, u16>;
impl R {
    #[doc = "Bits 0:11 - The bit is used to configure the ibus permission control section boundary2"]
    #[inline(always)]
    pub fn ibus_pms_boundary2(&self) -> IbusPmsBoundary2R {
        IbusPmsBoundary2R::new((self.bits & 0x0fff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:11 - The bit is used to configure the ibus permission control section boundary2"]
    #[inline(always)]
    pub fn ibus_pms_boundary2(&mut self) -> IbusPmsBoundary2W<'_, IbusPmsTblBoundary2Spec> {
        IbusPmsBoundary2W::new(self, 0)
    }
}
#[doc = "This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`ibus_pms_tbl_boundary2::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ibus_pms_tbl_boundary2::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IbusPmsTblBoundary2Spec;
impl crate::RegisterSpec for IbusPmsTblBoundary2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ibus_pms_tbl_boundary2::R`](R) reader structure"]
impl crate::Readable for IbusPmsTblBoundary2Spec {}
#[doc = "`write(|w| ..)` method takes [`ibus_pms_tbl_boundary2::W`](W) writer structure"]
impl crate::Writable for IbusPmsTblBoundary2Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets IBUS_PMS_TBL_BOUNDARY2 to value 0x0800"]
impl crate::Resettable for IbusPmsTblBoundary2Spec {
    const RESET_VALUE: u32 = 0x0800;
}
