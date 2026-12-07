#[doc = "Register `irrx_int_sts` reader"]
pub type R = crate::R<IrrxIntStsSpec>;
#[doc = "Register `irrx_int_sts` writer"]
pub type W = crate::W<IrrxIntStsSpec>;
#[doc = "Field `irrx_end_int` reader - "]
pub type IrrxEndIntR = crate::BitReader;
#[doc = "Field `irrx_end_int` writer - "]
pub type IrrxEndIntW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `irrx_frdy_int` reader - "]
pub type IrrxFrdyIntR = crate::BitReader;
#[doc = "Field `irrx_frdy_int` writer - "]
pub type IrrxFrdyIntW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `irrx_fer_int` reader - "]
pub type IrrxFerIntR = crate::BitReader;
#[doc = "Field `irrx_fer_int` writer - "]
pub type IrrxFerIntW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ir_cr_irrx_end_mask` reader - "]
pub type IrCrIrrxEndMaskR = crate::BitReader;
#[doc = "Field `ir_cr_irrx_end_mask` writer - "]
pub type IrCrIrrxEndMaskW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ir_cr_irrx_frdy_mask` reader - "]
pub type IrCrIrrxFrdyMaskR = crate::BitReader;
#[doc = "Field `ir_cr_irrx_frdy_mask` writer - "]
pub type IrCrIrrxFrdyMaskW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ir_cr_irrx_fer_mask` reader - "]
pub type IrCrIrrxFerMaskR = crate::BitReader;
#[doc = "Field `ir_cr_irrx_fer_mask` writer - "]
pub type IrCrIrrxFerMaskW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ir_cr_irrx_end_clr` reader - "]
pub type IrCrIrrxEndClrR = crate::BitReader;
#[doc = "Field `ir_cr_irrx_end_clr` writer - "]
pub type IrCrIrrxEndClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ir_cr_irrx_end_en` reader - "]
pub type IrCrIrrxEndEnR = crate::BitReader;
#[doc = "Field `ir_cr_irrx_end_en` writer - "]
pub type IrCrIrrxEndEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ir_cr_irrx_frdy_en` reader - "]
pub type IrCrIrrxFrdyEnR = crate::BitReader;
#[doc = "Field `ir_cr_irrx_frdy_en` writer - "]
pub type IrCrIrrxFrdyEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ir_cr_irrx_fer_en` reader - "]
pub type IrCrIrrxFerEnR = crate::BitReader;
#[doc = "Field `ir_cr_irrx_fer_en` writer - "]
pub type IrCrIrrxFerEnW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn irrx_end_int(&self) -> IrrxEndIntR {
        IrrxEndIntR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn irrx_frdy_int(&self) -> IrrxFrdyIntR {
        IrrxFrdyIntR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn irrx_fer_int(&self) -> IrrxFerIntR {
        IrrxFerIntR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn ir_cr_irrx_end_mask(&self) -> IrCrIrrxEndMaskR {
        IrCrIrrxEndMaskR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn ir_cr_irrx_frdy_mask(&self) -> IrCrIrrxFrdyMaskR {
        IrCrIrrxFrdyMaskR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn ir_cr_irrx_fer_mask(&self) -> IrCrIrrxFerMaskR {
        IrCrIrrxFerMaskR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn ir_cr_irrx_end_clr(&self) -> IrCrIrrxEndClrR {
        IrCrIrrxEndClrR::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn ir_cr_irrx_end_en(&self) -> IrCrIrrxEndEnR {
        IrCrIrrxEndEnR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn ir_cr_irrx_frdy_en(&self) -> IrCrIrrxFrdyEnR {
        IrCrIrrxFrdyEnR::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn ir_cr_irrx_fer_en(&self) -> IrCrIrrxFerEnR {
        IrCrIrrxFerEnR::new(((self.bits >> 26) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn irrx_end_int(&mut self) -> IrrxEndIntW<'_, IrrxIntStsSpec> {
        IrrxEndIntW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn irrx_frdy_int(&mut self) -> IrrxFrdyIntW<'_, IrrxIntStsSpec> {
        IrrxFrdyIntW::new(self, 1)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn irrx_fer_int(&mut self) -> IrrxFerIntW<'_, IrrxIntStsSpec> {
        IrrxFerIntW::new(self, 2)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn ir_cr_irrx_end_mask(&mut self) -> IrCrIrrxEndMaskW<'_, IrrxIntStsSpec> {
        IrCrIrrxEndMaskW::new(self, 8)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn ir_cr_irrx_frdy_mask(&mut self) -> IrCrIrrxFrdyMaskW<'_, IrrxIntStsSpec> {
        IrCrIrrxFrdyMaskW::new(self, 9)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn ir_cr_irrx_fer_mask(&mut self) -> IrCrIrrxFerMaskW<'_, IrrxIntStsSpec> {
        IrCrIrrxFerMaskW::new(self, 10)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn ir_cr_irrx_end_clr(&mut self) -> IrCrIrrxEndClrW<'_, IrrxIntStsSpec> {
        IrCrIrrxEndClrW::new(self, 16)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn ir_cr_irrx_end_en(&mut self) -> IrCrIrrxEndEnW<'_, IrrxIntStsSpec> {
        IrCrIrrxEndEnW::new(self, 24)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn ir_cr_irrx_frdy_en(&mut self) -> IrCrIrrxFrdyEnW<'_, IrrxIntStsSpec> {
        IrCrIrrxFrdyEnW::new(self, 25)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn ir_cr_irrx_fer_en(&mut self) -> IrCrIrrxFerEnW<'_, IrrxIntStsSpec> {
        IrCrIrrxFerEnW::new(self, 26)
    }
}
#[doc = "irrx_int_sts (from bouffalo_sdk lhal)\n\nYou can [`read`](crate::Reg::read) this register and get [`irrx_int_sts::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`irrx_int_sts::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IrrxIntStsSpec;
impl crate::RegisterSpec for IrrxIntStsSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`irrx_int_sts::R`](R) reader structure"]
impl crate::Readable for IrrxIntStsSpec {}
#[doc = "`write(|w| ..)` method takes [`irrx_int_sts::W`](W) writer structure"]
impl crate::Writable for IrrxIntStsSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets irrx_int_sts to value 0"]
impl crate::Resettable for IrrxIntStsSpec {}
