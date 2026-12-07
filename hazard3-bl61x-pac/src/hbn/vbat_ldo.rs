#[doc = "Register `vbat_ldo` reader"]
pub type R = crate::R<VbatLdoSpec>;
#[doc = "Register `vbat_ldo` writer"]
pub type W = crate::W<VbatLdoSpec>;
#[doc = "Field `ldo33_bm_aon` reader - "]
pub type Ldo33BmAonR = crate::FieldReader;
#[doc = "Field `ldo33_bm_aon` writer - "]
pub type Ldo33BmAonW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `ldo33_cc_aon` reader - "]
pub type Ldo33CcAonR = crate::FieldReader;
#[doc = "Field `ldo33_cc_aon` writer - "]
pub type Ldo33CcAonW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `ldo33_ocp_en_aon` reader - "]
pub type Ldo33OcpEnAonR = crate::BitReader;
#[doc = "Field `ldo33_ocp_en_aon` writer - "]
pub type Ldo33OcpEnAonW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ldo33_ocp_th_aon` reader - "]
pub type Ldo33OcpThAonR = crate::FieldReader;
#[doc = "Field `ldo33_ocp_th_aon` writer - "]
pub type Ldo33OcpThAonW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `ldo33_sstart_delay_aon` reader - "]
pub type Ldo33SstartDelayAonR = crate::FieldReader;
#[doc = "Field `ldo33_sstart_delay_aon` writer - "]
pub type Ldo33SstartDelayAonW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `ldo33_sstart_en_aon` reader - "]
pub type Ldo33SstartEnAonR = crate::BitReader;
#[doc = "Field `ldo33_sstart_en_aon` writer - "]
pub type Ldo33SstartEnAonW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ldo33_vout_sel_aon` reader - "]
pub type Ldo33VoutSelAonR = crate::FieldReader;
#[doc = "Field `ldo33_vout_sel_aon` writer - "]
pub type Ldo33VoutSelAonW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `ldo33_vout_trim_aon` reader - "]
pub type Ldo33VoutTrimAonR = crate::FieldReader;
#[doc = "Field `ldo33_vout_trim_aon` writer - "]
pub type Ldo33VoutTrimAonW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `ldo33_otp_en_aon` reader - "]
pub type Ldo33OtpEnAonR = crate::BitReader;
#[doc = "Field `ldo33_otp_en_aon` writer - "]
pub type Ldo33OtpEnAonW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ldo33_otp_out_aon` reader - "]
pub type Ldo33OtpOutAonR = crate::BitReader;
#[doc = "Field `ldo33_ocp_out_aon` reader - "]
pub type Ldo33OcpOutAonR = crate::BitReader;
#[doc = "Field `ten_ldo33_aon` reader - "]
pub type TenLdo33AonR = crate::BitReader;
#[doc = "Field `ten_ldo33_aon` writer - "]
pub type TenLdo33AonW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ldo33_otp_th_aon` reader - "]
pub type Ldo33OtpThAonR = crate::FieldReader;
#[doc = "Field `ldo33_otp_th_aon` writer - "]
pub type Ldo33OtpThAonW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `ldo33_otp_sd_aon` reader - "]
pub type Ldo33OtpSdAonR = crate::BitReader;
#[doc = "Field `ldo33_otp_sd_aon` writer - "]
pub type Ldo33OtpSdAonW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:1"]
    #[inline(always)]
    pub fn ldo33_bm_aon(&self) -> Ldo33BmAonR {
        Ldo33BmAonR::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 4:6"]
    #[inline(always)]
    pub fn ldo33_cc_aon(&self) -> Ldo33CcAonR {
        Ldo33CcAonR::new(((self.bits >> 4) & 7) as u8)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn ldo33_ocp_en_aon(&self) -> Ldo33OcpEnAonR {
        Ldo33OcpEnAonR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bits 8:10"]
    #[inline(always)]
    pub fn ldo33_ocp_th_aon(&self) -> Ldo33OcpThAonR {
        Ldo33OcpThAonR::new(((self.bits >> 8) & 7) as u8)
    }
    #[doc = "Bits 12:14"]
    #[inline(always)]
    pub fn ldo33_sstart_delay_aon(&self) -> Ldo33SstartDelayAonR {
        Ldo33SstartDelayAonR::new(((self.bits >> 12) & 7) as u8)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn ldo33_sstart_en_aon(&self) -> Ldo33SstartEnAonR {
        Ldo33SstartEnAonR::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn ldo33_vout_sel_aon(&self) -> Ldo33VoutSelAonR {
        Ldo33VoutSelAonR::new(((self.bits >> 16) & 0x0f) as u8)
    }
    #[doc = "Bits 20:23"]
    #[inline(always)]
    pub fn ldo33_vout_trim_aon(&self) -> Ldo33VoutTrimAonR {
        Ldo33VoutTrimAonR::new(((self.bits >> 20) & 0x0f) as u8)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn ldo33_otp_en_aon(&self) -> Ldo33OtpEnAonR {
        Ldo33OtpEnAonR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn ldo33_otp_out_aon(&self) -> Ldo33OtpOutAonR {
        Ldo33OtpOutAonR::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn ldo33_ocp_out_aon(&self) -> Ldo33OcpOutAonR {
        Ldo33OcpOutAonR::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27"]
    #[inline(always)]
    pub fn ten_ldo33_aon(&self) -> TenLdo33AonR {
        TenLdo33AonR::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bits 28:30"]
    #[inline(always)]
    pub fn ldo33_otp_th_aon(&self) -> Ldo33OtpThAonR {
        Ldo33OtpThAonR::new(((self.bits >> 28) & 7) as u8)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn ldo33_otp_sd_aon(&self) -> Ldo33OtpSdAonR {
        Ldo33OtpSdAonR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:1"]
    #[inline(always)]
    pub fn ldo33_bm_aon(&mut self) -> Ldo33BmAonW<'_, VbatLdoSpec> {
        Ldo33BmAonW::new(self, 0)
    }
    #[doc = "Bits 4:6"]
    #[inline(always)]
    pub fn ldo33_cc_aon(&mut self) -> Ldo33CcAonW<'_, VbatLdoSpec> {
        Ldo33CcAonW::new(self, 4)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn ldo33_ocp_en_aon(&mut self) -> Ldo33OcpEnAonW<'_, VbatLdoSpec> {
        Ldo33OcpEnAonW::new(self, 7)
    }
    #[doc = "Bits 8:10"]
    #[inline(always)]
    pub fn ldo33_ocp_th_aon(&mut self) -> Ldo33OcpThAonW<'_, VbatLdoSpec> {
        Ldo33OcpThAonW::new(self, 8)
    }
    #[doc = "Bits 12:14"]
    #[inline(always)]
    pub fn ldo33_sstart_delay_aon(&mut self) -> Ldo33SstartDelayAonW<'_, VbatLdoSpec> {
        Ldo33SstartDelayAonW::new(self, 12)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn ldo33_sstart_en_aon(&mut self) -> Ldo33SstartEnAonW<'_, VbatLdoSpec> {
        Ldo33SstartEnAonW::new(self, 15)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn ldo33_vout_sel_aon(&mut self) -> Ldo33VoutSelAonW<'_, VbatLdoSpec> {
        Ldo33VoutSelAonW::new(self, 16)
    }
    #[doc = "Bits 20:23"]
    #[inline(always)]
    pub fn ldo33_vout_trim_aon(&mut self) -> Ldo33VoutTrimAonW<'_, VbatLdoSpec> {
        Ldo33VoutTrimAonW::new(self, 20)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn ldo33_otp_en_aon(&mut self) -> Ldo33OtpEnAonW<'_, VbatLdoSpec> {
        Ldo33OtpEnAonW::new(self, 24)
    }
    #[doc = "Bit 27"]
    #[inline(always)]
    pub fn ten_ldo33_aon(&mut self) -> TenLdo33AonW<'_, VbatLdoSpec> {
        TenLdo33AonW::new(self, 27)
    }
    #[doc = "Bits 28:30"]
    #[inline(always)]
    pub fn ldo33_otp_th_aon(&mut self) -> Ldo33OtpThAonW<'_, VbatLdoSpec> {
        Ldo33OtpThAonW::new(self, 28)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn ldo33_otp_sd_aon(&mut self) -> Ldo33OtpSdAonW<'_, VbatLdoSpec> {
        Ldo33OtpSdAonW::new(self, 31)
    }
}
#[doc = "vbat_ldo register\n\nYou can [`read`](crate::Reg::read) this register and get [`vbat_ldo::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`vbat_ldo::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct VbatLdoSpec;
impl crate::RegisterSpec for VbatLdoSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`vbat_ldo::R`](R) reader structure"]
impl crate::Readable for VbatLdoSpec {}
#[doc = "`write(|w| ..)` method takes [`vbat_ldo::W`](W) writer structure"]
impl crate::Writable for VbatLdoSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets vbat_ldo to value 0x718b_b591"]
impl crate::Resettable for VbatLdoSpec {
    const RESET_VALUE: u32 = 0x718b_b591;
}
