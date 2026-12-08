#[doc = "Register `irrx_pw_config` reader"]
pub type R = crate::R<IrrxPwConfigSpec>;
#[doc = "Register `irrx_pw_config` writer"]
pub type W = crate::W<IrrxPwConfigSpec>;
#[doc = "Field `ir_cr_irrx_data_th` reader - "]
pub type IrCrIrrxDataThR = crate::FieldReader<u16>;
#[doc = "Field `ir_cr_irrx_data_th` writer - "]
pub type IrCrIrrxDataThW<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
#[doc = "Field `ir_cr_irrx_end_th` reader - "]
pub type IrCrIrrxEndThR = crate::FieldReader<u16>;
#[doc = "Field `ir_cr_irrx_end_th` writer - "]
pub type IrCrIrrxEndThW<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
impl R {
    #[doc = "Bits 0:15"]
    #[inline(always)]
    pub fn ir_cr_irrx_data_th(&self) -> IrCrIrrxDataThR {
        IrCrIrrxDataThR::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31"]
    #[inline(always)]
    pub fn ir_cr_irrx_end_th(&self) -> IrCrIrrxEndThR {
        IrCrIrrxEndThR::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15"]
    #[inline(always)]
    pub fn ir_cr_irrx_data_th(&mut self) -> IrCrIrrxDataThW<'_, IrrxPwConfigSpec> {
        IrCrIrrxDataThW::new(self, 0)
    }
    #[doc = "Bits 16:31"]
    #[inline(always)]
    pub fn ir_cr_irrx_end_th(&mut self) -> IrCrIrrxEndThW<'_, IrrxPwConfigSpec> {
        IrCrIrrxEndThW::new(self, 16)
    }
}
#[doc = "irrx_pw_config (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`irrx_pw_config::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`irrx_pw_config::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IrrxPwConfigSpec;
impl crate::RegisterSpec for IrrxPwConfigSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`irrx_pw_config::R`](R) reader structure"]
impl crate::Readable for IrrxPwConfigSpec {}
#[doc = "`write(|w| ..)` method takes [`irrx_pw_config::W`](W) writer structure"]
impl crate::Writable for IrrxPwConfigSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets irrx_pw_config to value 0x2327_0d47"]
impl crate::Resettable for IrrxPwConfigSpec {
    const RESET_VALUE: u32 = 0x2327_0d47;
}
