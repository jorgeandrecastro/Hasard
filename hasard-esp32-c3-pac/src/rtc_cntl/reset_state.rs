#[doc = "Register `RESET_STATE` reader"]
pub type R = crate::R<ResetStateSpec>;
#[doc = "Register `RESET_STATE` writer"]
pub type W = crate::W<ResetStateSpec>;
#[doc = "Field `RESET_CAUSE_PROCPU` reader - reset cause of PRO CPU"]
pub type ResetCauseProcpuR = crate::FieldReader;
#[doc = "Field `RESET_CAUSE_APPCPU` reader - reset cause of APP CPU"]
pub type ResetCauseAppcpuR = crate::FieldReader;
#[doc = "Field `STAT_VECTOR_SEL_APPCPU` reader - APP CPU state vector sel"]
pub type StatVectorSelAppcpuR = crate::BitReader;
#[doc = "Field `STAT_VECTOR_SEL_APPCPU` writer - APP CPU state vector sel"]
pub type StatVectorSelAppcpuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `STAT_VECTOR_SEL_PROCPU` reader - PRO CPU state vector sel"]
pub type StatVectorSelProcpuR = crate::BitReader;
#[doc = "Field `STAT_VECTOR_SEL_PROCPU` writer - PRO CPU state vector sel"]
pub type StatVectorSelProcpuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ALL_RESET_FLAG_PROCPU` reader - PRO CPU reset_flag"]
pub type AllResetFlagProcpuR = crate::BitReader;
#[doc = "Field `ALL_RESET_FLAG_APPCPU` reader - APP CPU reset flag"]
pub type AllResetFlagAppcpuR = crate::BitReader;
#[doc = "Field `ALL_RESET_FLAG_CLR_PROCPU` writer - clear PRO CPU reset_flag"]
pub type AllResetFlagClrProcpuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ALL_RESET_FLAG_CLR_APPCPU` writer - clear APP CPU reset flag"]
pub type AllResetFlagClrAppcpuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `OCD_HALT_ON_RESET_APPCPU` reader - APPCPU OcdHaltOnReset"]
pub type OcdHaltOnResetAppcpuR = crate::BitReader;
#[doc = "Field `OCD_HALT_ON_RESET_APPCPU` writer - APPCPU OcdHaltOnReset"]
pub type OcdHaltOnResetAppcpuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `OCD_HALT_ON_RESET_PROCPU` reader - PROCPU OcdHaltOnReset"]
pub type OcdHaltOnResetProcpuR = crate::BitReader;
#[doc = "Field `OCD_HALT_ON_RESET_PROCPU` writer - PROCPU OcdHaltOnReset"]
pub type OcdHaltOnResetProcpuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `JTAG_RESET_FLAG_PROCPU` reader - configure jtag reset configure"]
pub type JtagResetFlagProcpuR = crate::BitReader;
#[doc = "Field `JTAG_RESET_FLAG_APPCPU` reader - configure jtag reset configure"]
pub type JtagResetFlagAppcpuR = crate::BitReader;
#[doc = "Field `JTAG_RESET_FLAG_CLR_PROCPU` writer - configure jtag reset configure"]
pub type JtagResetFlagClrProcpuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `JTAG_RESET_FLAG_CLR_APPCPU` writer - configure jtag reset configure"]
pub type JtagResetFlagClrAppcpuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `DRESET_MASK_APPCPU` reader - configure dreset configure"]
pub type DresetMaskAppcpuR = crate::BitReader;
#[doc = "Field `DRESET_MASK_APPCPU` writer - configure dreset configure"]
pub type DresetMaskAppcpuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `DRESET_MASK_PROCPU` reader - configure dreset configure"]
pub type DresetMaskProcpuR = crate::BitReader;
#[doc = "Field `DRESET_MASK_PROCPU` writer - configure dreset configure"]
pub type DresetMaskProcpuW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:5 - reset cause of PRO CPU"]
    #[inline(always)]
    pub fn reset_cause_procpu(&self) -> ResetCauseProcpuR {
        ResetCauseProcpuR::new((self.bits & 0x3f) as u8)
    }
    #[doc = "Bits 6:11 - reset cause of APP CPU"]
    #[inline(always)]
    pub fn reset_cause_appcpu(&self) -> ResetCauseAppcpuR {
        ResetCauseAppcpuR::new(((self.bits >> 6) & 0x3f) as u8)
    }
    #[doc = "Bit 12 - APP CPU state vector sel"]
    #[inline(always)]
    pub fn stat_vector_sel_appcpu(&self) -> StatVectorSelAppcpuR {
        StatVectorSelAppcpuR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - PRO CPU state vector sel"]
    #[inline(always)]
    pub fn stat_vector_sel_procpu(&self) -> StatVectorSelProcpuR {
        StatVectorSelProcpuR::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - PRO CPU reset_flag"]
    #[inline(always)]
    pub fn all_reset_flag_procpu(&self) -> AllResetFlagProcpuR {
        AllResetFlagProcpuR::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - APP CPU reset flag"]
    #[inline(always)]
    pub fn all_reset_flag_appcpu(&self) -> AllResetFlagAppcpuR {
        AllResetFlagAppcpuR::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 18 - APPCPU OcdHaltOnReset"]
    #[inline(always)]
    pub fn ocd_halt_on_reset_appcpu(&self) -> OcdHaltOnResetAppcpuR {
        OcdHaltOnResetAppcpuR::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - PROCPU OcdHaltOnReset"]
    #[inline(always)]
    pub fn ocd_halt_on_reset_procpu(&self) -> OcdHaltOnResetProcpuR {
        OcdHaltOnResetProcpuR::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - configure jtag reset configure"]
    #[inline(always)]
    pub fn jtag_reset_flag_procpu(&self) -> JtagResetFlagProcpuR {
        JtagResetFlagProcpuR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - configure jtag reset configure"]
    #[inline(always)]
    pub fn jtag_reset_flag_appcpu(&self) -> JtagResetFlagAppcpuR {
        JtagResetFlagAppcpuR::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 24 - configure dreset configure"]
    #[inline(always)]
    pub fn dreset_mask_appcpu(&self) -> DresetMaskAppcpuR {
        DresetMaskAppcpuR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - configure dreset configure"]
    #[inline(always)]
    pub fn dreset_mask_procpu(&self) -> DresetMaskProcpuR {
        DresetMaskProcpuR::new(((self.bits >> 25) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 12 - APP CPU state vector sel"]
    #[inline(always)]
    pub fn stat_vector_sel_appcpu(&mut self) -> StatVectorSelAppcpuW<'_, ResetStateSpec> {
        StatVectorSelAppcpuW::new(self, 12)
    }
    #[doc = "Bit 13 - PRO CPU state vector sel"]
    #[inline(always)]
    pub fn stat_vector_sel_procpu(&mut self) -> StatVectorSelProcpuW<'_, ResetStateSpec> {
        StatVectorSelProcpuW::new(self, 13)
    }
    #[doc = "Bit 16 - clear PRO CPU reset_flag"]
    #[inline(always)]
    pub fn all_reset_flag_clr_procpu(&mut self) -> AllResetFlagClrProcpuW<'_, ResetStateSpec> {
        AllResetFlagClrProcpuW::new(self, 16)
    }
    #[doc = "Bit 17 - clear APP CPU reset flag"]
    #[inline(always)]
    pub fn all_reset_flag_clr_appcpu(&mut self) -> AllResetFlagClrAppcpuW<'_, ResetStateSpec> {
        AllResetFlagClrAppcpuW::new(self, 17)
    }
    #[doc = "Bit 18 - APPCPU OcdHaltOnReset"]
    #[inline(always)]
    pub fn ocd_halt_on_reset_appcpu(&mut self) -> OcdHaltOnResetAppcpuW<'_, ResetStateSpec> {
        OcdHaltOnResetAppcpuW::new(self, 18)
    }
    #[doc = "Bit 19 - PROCPU OcdHaltOnReset"]
    #[inline(always)]
    pub fn ocd_halt_on_reset_procpu(&mut self) -> OcdHaltOnResetProcpuW<'_, ResetStateSpec> {
        OcdHaltOnResetProcpuW::new(self, 19)
    }
    #[doc = "Bit 22 - configure jtag reset configure"]
    #[inline(always)]
    pub fn jtag_reset_flag_clr_procpu(&mut self) -> JtagResetFlagClrProcpuW<'_, ResetStateSpec> {
        JtagResetFlagClrProcpuW::new(self, 22)
    }
    #[doc = "Bit 23 - configure jtag reset configure"]
    #[inline(always)]
    pub fn jtag_reset_flag_clr_appcpu(&mut self) -> JtagResetFlagClrAppcpuW<'_, ResetStateSpec> {
        JtagResetFlagClrAppcpuW::new(self, 23)
    }
    #[doc = "Bit 24 - configure dreset configure"]
    #[inline(always)]
    pub fn dreset_mask_appcpu(&mut self) -> DresetMaskAppcpuW<'_, ResetStateSpec> {
        DresetMaskAppcpuW::new(self, 24)
    }
    #[doc = "Bit 25 - configure dreset configure"]
    #[inline(always)]
    pub fn dreset_mask_procpu(&mut self) -> DresetMaskProcpuW<'_, ResetStateSpec> {
        DresetMaskProcpuW::new(self, 25)
    }
}
#[doc = "rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`reset_state::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`reset_state::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ResetStateSpec;
impl crate::RegisterSpec for ResetStateSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`reset_state::R`](R) reader structure"]
impl crate::Readable for ResetStateSpec {}
#[doc = "`write(|w| ..)` method takes [`reset_state::W`](W) writer structure"]
impl crate::Writable for ResetStateSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets RESET_STATE to value 0x3000"]
impl crate::Resettable for ResetStateSpec {
    const RESET_VALUE: u32 = 0x3000;
}
