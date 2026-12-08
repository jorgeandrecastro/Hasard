#[doc = "Register `irrx_data_count` reader"]
pub type R = crate::R<IrrxDataCountSpec>;
#[doc = "Field `ir_sts_irrx_data_cnt` reader - "]
pub type IrStsIrrxDataCntR = crate::FieldReader;
impl R {
    #[doc = "Bits 0:6"]
    #[inline(always)]
    pub fn ir_sts_irrx_data_cnt(&self) -> IrStsIrrxDataCntR {
        IrStsIrrxDataCntR::new((self.bits & 0x7f) as u8)
    }
}
#[doc = "irrx_data_count (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`irrx_data_count::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IrrxDataCountSpec;
impl crate::RegisterSpec for IrrxDataCountSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`irrx_data_count::R`](R) reader structure"]
impl crate::Readable for IrrxDataCountSpec {}
#[doc = "`reset()` method sets irrx_data_count to value 0"]
impl crate::Resettable for IrrxDataCountSpec {}
