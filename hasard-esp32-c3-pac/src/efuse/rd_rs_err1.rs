#[doc = "Register `RD_RS_ERR1` reader"]
pub type R = crate::R<RdRsErr1Spec>;
#[doc = "Field `KEY5_ERR_NUM` reader - The value of this signal means the number of error bytes."]
pub type Key5ErrNumR = crate::FieldReader;
#[doc = "Field `KEY5_FAIL` reader - 0: Means no failure and that the data of KEY5 is reliable 1: Means that programming user data failed and the number of error bytes is over 6."]
pub type Key5FailR = crate::BitReader;
#[doc = "Field `SYS_PART2_ERR_NUM` reader - The value of this signal means the number of error bytes."]
pub type SysPart2ErrNumR = crate::FieldReader;
#[doc = "Field `SYS_PART2_FAIL` reader - 0: Means no failure and that the data of system part2 is reliable 1: Means that programming user data failed and the number of error bytes is over 6."]
pub type SysPart2FailR = crate::BitReader;
impl R {
    #[doc = "Bits 0:2 - The value of this signal means the number of error bytes."]
    #[inline(always)]
    pub fn key5_err_num(&self) -> Key5ErrNumR {
        Key5ErrNumR::new((self.bits & 7) as u8)
    }
    #[doc = "Bit 3 - 0: Means no failure and that the data of KEY5 is reliable 1: Means that programming user data failed and the number of error bytes is over 6."]
    #[inline(always)]
    pub fn key5_fail(&self) -> Key5FailR {
        Key5FailR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bits 4:6 - The value of this signal means the number of error bytes."]
    #[inline(always)]
    pub fn sys_part2_err_num(&self) -> SysPart2ErrNumR {
        SysPart2ErrNumR::new(((self.bits >> 4) & 7) as u8)
    }
    #[doc = "Bit 7 - 0: Means no failure and that the data of system part2 is reliable 1: Means that programming user data failed and the number of error bytes is over 6."]
    #[inline(always)]
    pub fn sys_part2_fail(&self) -> SysPart2FailR {
        SysPart2FailR::new(((self.bits >> 7) & 1) != 0)
    }
}
#[doc = "Programming error record register 1 of BLOCK1-10.\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_rs_err1::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RdRsErr1Spec;
impl crate::RegisterSpec for RdRsErr1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rd_rs_err1::R`](R) reader structure"]
impl crate::Readable for RdRsErr1Spec {}
#[doc = "`reset()` method sets RD_RS_ERR1 to value 0"]
impl crate::Resettable for RdRsErr1Spec {}
