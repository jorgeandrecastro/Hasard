#[doc = "Register `DBUS_PMS_TBL_ATTR` reader"]
pub type R = crate::R<DbusPmsTblAttrSpec>;
#[doc = "Register `DBUS_PMS_TBL_ATTR` writer"]
pub type W = crate::W<DbusPmsTblAttrSpec>;
#[doc = "Field `DBUS_PMS_SCT1_ATTR` reader - The bit is used to configure attribute of the dbus permission control section1, bit0: load in world0, bit2: load in world1"]
pub type DbusPmsSct1AttrR = crate::FieldReader;
#[doc = "Field `DBUS_PMS_SCT1_ATTR` writer - The bit is used to configure attribute of the dbus permission control section1, bit0: load in world0, bit2: load in world1"]
pub type DbusPmsSct1AttrW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `DBUS_PMS_SCT2_ATTR` reader - The bit is used to configure attribute of the dbus permission control section2, bit0: load in world0, bit2: load in world1"]
pub type DbusPmsSct2AttrR = crate::FieldReader;
#[doc = "Field `DBUS_PMS_SCT2_ATTR` writer - The bit is used to configure attribute of the dbus permission control section2, bit0: load in world0, bit2: load in world1"]
pub type DbusPmsSct2AttrW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bits 0:1 - The bit is used to configure attribute of the dbus permission control section1, bit0: load in world0, bit2: load in world1"]
    #[inline(always)]
    pub fn dbus_pms_sct1_attr(&self) -> DbusPmsSct1AttrR {
        DbusPmsSct1AttrR::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 2:3 - The bit is used to configure attribute of the dbus permission control section2, bit0: load in world0, bit2: load in world1"]
    #[inline(always)]
    pub fn dbus_pms_sct2_attr(&self) -> DbusPmsSct2AttrR {
        DbusPmsSct2AttrR::new(((self.bits >> 2) & 3) as u8)
    }
}
impl W {
    #[doc = "Bits 0:1 - The bit is used to configure attribute of the dbus permission control section1, bit0: load in world0, bit2: load in world1"]
    #[inline(always)]
    pub fn dbus_pms_sct1_attr(&mut self) -> DbusPmsSct1AttrW<'_, DbusPmsTblAttrSpec> {
        DbusPmsSct1AttrW::new(self, 0)
    }
    #[doc = "Bits 2:3 - The bit is used to configure attribute of the dbus permission control section2, bit0: load in world0, bit2: load in world1"]
    #[inline(always)]
    pub fn dbus_pms_sct2_attr(&mut self) -> DbusPmsSct2AttrW<'_, DbusPmsTblAttrSpec> {
        DbusPmsSct2AttrW::new(self, 2)
    }
}
#[doc = "This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`dbus_pms_tbl_attr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dbus_pms_tbl_attr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DbusPmsTblAttrSpec;
impl crate::RegisterSpec for DbusPmsTblAttrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dbus_pms_tbl_attr::R`](R) reader structure"]
impl crate::Readable for DbusPmsTblAttrSpec {}
#[doc = "`write(|w| ..)` method takes [`dbus_pms_tbl_attr::W`](W) writer structure"]
impl crate::Writable for DbusPmsTblAttrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DBUS_PMS_TBL_ATTR to value 0x0f"]
impl crate::Resettable for DbusPmsTblAttrSpec {
    const RESET_VALUE: u32 = 0x0f;
}
