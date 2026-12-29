#[doc = "Register `IBUS_PMS_TBL_ATTR` reader"]
pub type R = crate::R<IbusPmsTblAttrSpec>;
#[doc = "Register `IBUS_PMS_TBL_ATTR` writer"]
pub type W = crate::W<IbusPmsTblAttrSpec>;
#[doc = "Field `IBUS_PMS_SCT1_ATTR` reader - The bit is used to configure attribute of the ibus permission control section1, bit0: fetch in world0, bit1: load in world0, bit2: fetch in world1, bit3: load in world1"]
pub type IbusPmsSct1AttrR = crate::FieldReader;
#[doc = "Field `IBUS_PMS_SCT1_ATTR` writer - The bit is used to configure attribute of the ibus permission control section1, bit0: fetch in world0, bit1: load in world0, bit2: fetch in world1, bit3: load in world1"]
pub type IbusPmsSct1AttrW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `IBUS_PMS_SCT2_ATTR` reader - The bit is used to configure attribute of the ibus permission control section2, bit0: fetch in world0, bit1: load in world0, bit2: fetch in world1, bit3: load in world1"]
pub type IbusPmsSct2AttrR = crate::FieldReader;
#[doc = "Field `IBUS_PMS_SCT2_ATTR` writer - The bit is used to configure attribute of the ibus permission control section2, bit0: fetch in world0, bit1: load in world0, bit2: fetch in world1, bit3: load in world1"]
pub type IbusPmsSct2AttrW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
impl R {
    #[doc = "Bits 0:3 - The bit is used to configure attribute of the ibus permission control section1, bit0: fetch in world0, bit1: load in world0, bit2: fetch in world1, bit3: load in world1"]
    #[inline(always)]
    pub fn ibus_pms_sct1_attr(&self) -> IbusPmsSct1AttrR {
        IbusPmsSct1AttrR::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:7 - The bit is used to configure attribute of the ibus permission control section2, bit0: fetch in world0, bit1: load in world0, bit2: fetch in world1, bit3: load in world1"]
    #[inline(always)]
    pub fn ibus_pms_sct2_attr(&self) -> IbusPmsSct2AttrR {
        IbusPmsSct2AttrR::new(((self.bits >> 4) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:3 - The bit is used to configure attribute of the ibus permission control section1, bit0: fetch in world0, bit1: load in world0, bit2: fetch in world1, bit3: load in world1"]
    #[inline(always)]
    pub fn ibus_pms_sct1_attr(&mut self) -> IbusPmsSct1AttrW<'_, IbusPmsTblAttrSpec> {
        IbusPmsSct1AttrW::new(self, 0)
    }
    #[doc = "Bits 4:7 - The bit is used to configure attribute of the ibus permission control section2, bit0: fetch in world0, bit1: load in world0, bit2: fetch in world1, bit3: load in world1"]
    #[inline(always)]
    pub fn ibus_pms_sct2_attr(&mut self) -> IbusPmsSct2AttrW<'_, IbusPmsTblAttrSpec> {
        IbusPmsSct2AttrW::new(self, 4)
    }
}
#[doc = "This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`ibus_pms_tbl_attr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ibus_pms_tbl_attr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IbusPmsTblAttrSpec;
impl crate::RegisterSpec for IbusPmsTblAttrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ibus_pms_tbl_attr::R`](R) reader structure"]
impl crate::Readable for IbusPmsTblAttrSpec {}
#[doc = "`write(|w| ..)` method takes [`ibus_pms_tbl_attr::W`](W) writer structure"]
impl crate::Writable for IbusPmsTblAttrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets IBUS_PMS_TBL_ATTR to value 0xff"]
impl crate::Resettable for IbusPmsTblAttrSpec {
    const RESET_VALUE: u32 = 0xff;
}
