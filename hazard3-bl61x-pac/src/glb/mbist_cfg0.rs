#[doc = "Register `mbist_cfg0` reader"]
pub type R = crate::R<MbistCfg0Spec>;
#[doc = "Register `mbist_cfg0` writer"]
pub type W = crate::W<MbistCfg0Spec>;
#[doc = "Field `ocram_mbist_mode` reader - "]
pub type OcramMbistModeR = crate::FieldReader;
#[doc = "Field `ocram_mbist_mode` writer - "]
pub type OcramMbistModeW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `wram_mbist_mode` reader - "]
pub type WramMbistModeR = crate::FieldReader;
#[doc = "Field `wram_mbist_mode` writer - "]
pub type WramMbistModeW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `reg_wram_ocram_mbist_rst_n` reader - "]
pub type RegWramOcramMbistRstNR = crate::BitReader;
#[doc = "Field `reg_wram_ocram_mbist_rst_n` writer - "]
pub type RegWramOcramMbistRstNW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ocram_mbist_done` reader - "]
pub type OcramMbistDoneR = crate::FieldReader;
#[doc = "Field `wram_mbist_done` reader - "]
pub type WramMbistDoneR = crate::FieldReader;
#[doc = "Field `ocram_mbist_fail` reader - "]
pub type OcramMbistFailR = crate::FieldReader;
#[doc = "Field `wram_mbist_fail` reader - "]
pub type WramMbistFailR = crate::FieldReader;
impl R {
    #[doc = "Bits 0:3"]
    #[inline(always)]
    pub fn ocram_mbist_mode(&self) -> OcramMbistModeR {
        OcramMbistModeR::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:5"]
    #[inline(always)]
    pub fn wram_mbist_mode(&self) -> WramMbistModeR {
        WramMbistModeR::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn reg_wram_ocram_mbist_rst_n(&self) -> RegWramOcramMbistRstNR {
        RegWramOcramMbistRstNR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn ocram_mbist_done(&self) -> OcramMbistDoneR {
        OcramMbistDoneR::new(((self.bits >> 16) & 0x0f) as u8)
    }
    #[doc = "Bits 20:21"]
    #[inline(always)]
    pub fn wram_mbist_done(&self) -> WramMbistDoneR {
        WramMbistDoneR::new(((self.bits >> 20) & 3) as u8)
    }
    #[doc = "Bits 24:27"]
    #[inline(always)]
    pub fn ocram_mbist_fail(&self) -> OcramMbistFailR {
        OcramMbistFailR::new(((self.bits >> 24) & 0x0f) as u8)
    }
    #[doc = "Bits 28:29"]
    #[inline(always)]
    pub fn wram_mbist_fail(&self) -> WramMbistFailR {
        WramMbistFailR::new(((self.bits >> 28) & 3) as u8)
    }
}
impl W {
    #[doc = "Bits 0:3"]
    #[inline(always)]
    pub fn ocram_mbist_mode(&mut self) -> OcramMbistModeW<'_, MbistCfg0Spec> {
        OcramMbistModeW::new(self, 0)
    }
    #[doc = "Bits 4:5"]
    #[inline(always)]
    pub fn wram_mbist_mode(&mut self) -> WramMbistModeW<'_, MbistCfg0Spec> {
        WramMbistModeW::new(self, 4)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn reg_wram_ocram_mbist_rst_n(&mut self) -> RegWramOcramMbistRstNW<'_, MbistCfg0Spec> {
        RegWramOcramMbistRstNW::new(self, 8)
    }
}
#[doc = "mbist_cfg0 register\n\nYou can [`read`](crate::Reg::read) this register and get [`mbist_cfg0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mbist_cfg0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct MbistCfg0Spec;
impl crate::RegisterSpec for MbistCfg0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mbist_cfg0::R`](R) reader structure"]
impl crate::Readable for MbistCfg0Spec {}
#[doc = "`write(|w| ..)` method takes [`mbist_cfg0::W`](W) writer structure"]
impl crate::Writable for MbistCfg0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets mbist_cfg0 to value 0"]
impl crate::Resettable for MbistCfg0Spec {}
