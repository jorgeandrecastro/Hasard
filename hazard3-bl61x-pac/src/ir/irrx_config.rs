#[doc = "Register `irrx_config` reader"]
pub type R = crate::R<IrrxConfigSpec>;
#[doc = "Register `irrx_config` writer"]
pub type W = crate::W<IrrxConfigSpec>;
#[doc = "Field `ir_cr_irrx_en` reader - "]
pub type IrCrIrrxEnR = crate::BitReader;
#[doc = "Field `ir_cr_irrx_en` writer - "]
pub type IrCrIrrxEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ir_cr_irrx_in_inv` reader - "]
pub type IrCrIrrxInInvR = crate::BitReader;
#[doc = "Field `ir_cr_irrx_in_inv` writer - "]
pub type IrCrIrrxInInvW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ir_cr_irrx_mode` reader - "]
pub type IrCrIrrxModeR = crate::FieldReader;
#[doc = "Field `ir_cr_irrx_mode` writer - "]
pub type IrCrIrrxModeW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `ir_cr_irrx_deg_en` reader - "]
pub type IrCrIrrxDegEnR = crate::BitReader;
#[doc = "Field `ir_cr_irrx_deg_en` writer - "]
pub type IrCrIrrxDegEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ir_cr_irrx_deg_cnt` reader - "]
pub type IrCrIrrxDegCntR = crate::FieldReader;
#[doc = "Field `ir_cr_irrx_deg_cnt` writer - "]
pub type IrCrIrrxDegCntW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn ir_cr_irrx_en(&self) -> IrCrIrrxEnR {
        IrCrIrrxEnR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn ir_cr_irrx_in_inv(&self) -> IrCrIrrxInInvR {
        IrCrIrrxInInvR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn ir_cr_irrx_mode(&self) -> IrCrIrrxModeR {
        IrCrIrrxModeR::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn ir_cr_irrx_deg_en(&self) -> IrCrIrrxDegEnR {
        IrCrIrrxDegEnR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bits 8:11"]
    #[inline(always)]
    pub fn ir_cr_irrx_deg_cnt(&self) -> IrCrIrrxDegCntR {
        IrCrIrrxDegCntR::new(((self.bits >> 8) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn ir_cr_irrx_en(&mut self) -> IrCrIrrxEnW<'_, IrrxConfigSpec> {
        IrCrIrrxEnW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn ir_cr_irrx_in_inv(&mut self) -> IrCrIrrxInInvW<'_, IrrxConfigSpec> {
        IrCrIrrxInInvW::new(self, 1)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn ir_cr_irrx_mode(&mut self) -> IrCrIrrxModeW<'_, IrrxConfigSpec> {
        IrCrIrrxModeW::new(self, 2)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn ir_cr_irrx_deg_en(&mut self) -> IrCrIrrxDegEnW<'_, IrrxConfigSpec> {
        IrCrIrrxDegEnW::new(self, 4)
    }
    #[doc = "Bits 8:11"]
    #[inline(always)]
    pub fn ir_cr_irrx_deg_cnt(&mut self) -> IrCrIrrxDegCntW<'_, IrrxConfigSpec> {
        IrCrIrrxDegCntW::new(self, 8)
    }
}
#[doc = "irrx_config (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`irrx_config::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`irrx_config::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IrrxConfigSpec;
impl crate::RegisterSpec for IrrxConfigSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`irrx_config::R`](R) reader structure"]
impl crate::Readable for IrrxConfigSpec {}
#[doc = "`write(|w| ..)` method takes [`irrx_config::W`](W) writer structure"]
impl crate::Writable for IrrxConfigSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets irrx_config to value 0x02"]
impl crate::Resettable for IrrxConfigSpec {
    const RESET_VALUE: u32 = 0x02;
}
