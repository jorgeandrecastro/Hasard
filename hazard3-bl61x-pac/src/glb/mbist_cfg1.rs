#[doc = "Register `mbist_cfg1` reader"]
pub type R = crate::R<MbistCfg1Spec>;
#[doc = "Register `mbist_cfg1` writer"]
pub type W = crate::W<MbistCfg1Spec>;
#[doc = "Field `top_mbist_mode` reader - "]
pub type TopMbistModeR = crate::BitReader;
#[doc = "Field `top_mbist_mode` writer - "]
pub type TopMbistModeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `reg_top_mbist_rst_n` reader - "]
pub type RegTopMbistRstNR = crate::BitReader;
#[doc = "Field `reg_top_mbist_rst_n` writer - "]
pub type RegTopMbistRstNW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ef_mbist_done` reader - "]
pub type EfMbistDoneR = crate::FieldReader;
#[doc = "Field `usb_mbist_done` reader - "]
pub type UsbMbistDoneR = crate::BitReader;
#[doc = "Field `sdh_mbist_done` reader - "]
pub type SdhMbistDoneR = crate::BitReader;
#[doc = "Field `sec_mbist_done` reader - "]
pub type SecMbistDoneR = crate::BitReader;
#[doc = "Field `sf_mbist_done` reader - "]
pub type SfMbistDoneR = crate::BitReader;
#[doc = "Field `emac_mbist_done` reader - "]
pub type EmacMbistDoneR = crate::BitReader;
#[doc = "Field `ef_mbist_fail` reader - "]
pub type EfMbistFailR = crate::FieldReader;
#[doc = "Field `usb_mbist_fail` reader - "]
pub type UsbMbistFailR = crate::BitReader;
#[doc = "Field `sdh_mbist_fail` reader - "]
pub type SdhMbistFailR = crate::BitReader;
#[doc = "Field `sec_mbist_fail` reader - "]
pub type SecMbistFailR = crate::BitReader;
#[doc = "Field `sf_mbist_fail` reader - "]
pub type SfMbistFailR = crate::BitReader;
#[doc = "Field `emac_mbist_fail` reader - "]
pub type EmacMbistFailR = crate::BitReader;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn top_mbist_mode(&self) -> TopMbistModeR {
        TopMbistModeR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn reg_top_mbist_rst_n(&self) -> RegTopMbistRstNR {
        RegTopMbistRstNR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bits 16:17"]
    #[inline(always)]
    pub fn ef_mbist_done(&self) -> EfMbistDoneR {
        EfMbistDoneR::new(((self.bits >> 16) & 3) as u8)
    }
    #[doc = "Bit 18"]
    #[inline(always)]
    pub fn usb_mbist_done(&self) -> UsbMbistDoneR {
        UsbMbistDoneR::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19"]
    #[inline(always)]
    pub fn sdh_mbist_done(&self) -> SdhMbistDoneR {
        SdhMbistDoneR::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn sec_mbist_done(&self) -> SecMbistDoneR {
        SecMbistDoneR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn sf_mbist_done(&self) -> SfMbistDoneR {
        SfMbistDoneR::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn emac_mbist_done(&self) -> EmacMbistDoneR {
        EmacMbistDoneR::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bits 24:25"]
    #[inline(always)]
    pub fn ef_mbist_fail(&self) -> EfMbistFailR {
        EfMbistFailR::new(((self.bits >> 24) & 3) as u8)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn usb_mbist_fail(&self) -> UsbMbistFailR {
        UsbMbistFailR::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27"]
    #[inline(always)]
    pub fn sdh_mbist_fail(&self) -> SdhMbistFailR {
        SdhMbistFailR::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn sec_mbist_fail(&self) -> SecMbistFailR {
        SecMbistFailR::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29"]
    #[inline(always)]
    pub fn sf_mbist_fail(&self) -> SfMbistFailR {
        SfMbistFailR::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30"]
    #[inline(always)]
    pub fn emac_mbist_fail(&self) -> EmacMbistFailR {
        EmacMbistFailR::new(((self.bits >> 30) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn top_mbist_mode(&mut self) -> TopMbistModeW<'_, MbistCfg1Spec> {
        TopMbistModeW::new(self, 0)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn reg_top_mbist_rst_n(&mut self) -> RegTopMbistRstNW<'_, MbistCfg1Spec> {
        RegTopMbistRstNW::new(self, 8)
    }
}
#[doc = "mbist_cfg1 register\n\nYou can [`read`](crate::Reg::read) this register and get [`mbist_cfg1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mbist_cfg1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct MbistCfg1Spec;
impl crate::RegisterSpec for MbistCfg1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mbist_cfg1::R`](R) reader structure"]
impl crate::Readable for MbistCfg1Spec {}
#[doc = "`write(|w| ..)` method takes [`mbist_cfg1::W`](W) writer structure"]
impl crate::Writable for MbistCfg1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets mbist_cfg1 to value 0"]
impl crate::Resettable for MbistCfg1Spec {}
