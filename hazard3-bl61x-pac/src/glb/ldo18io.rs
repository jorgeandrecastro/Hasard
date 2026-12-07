#[doc = "Register `ldo18io` reader"]
pub type R = crate::R<Ldo18ioSpec>;
#[doc = "Register `ldo18io` writer"]
pub type W = crate::W<Ldo18ioSpec>;
#[doc = "Field `pu_ldo18io` reader - "]
pub type PuLdo18ioR = crate::BitReader;
#[doc = "Field `pu_ldo18io` writer - "]
pub type PuLdo18ioW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ldo18io_bypass` reader - "]
pub type Ldo18ioBypassR = crate::BitReader;
#[doc = "Field `ldo18io_bypass` writer - "]
pub type Ldo18ioBypassW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ten_ldo18io` reader - "]
pub type TenLdo18ioR = crate::BitReader;
#[doc = "Field `ten_ldo18io` writer - "]
pub type TenLdo18ioW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ldo18io_ocp_out` reader - "]
pub type Ldo18ioOcpOutR = crate::BitReader;
#[doc = "Field `ldo18io_bm` reader - "]
pub type Ldo18ioBmR = crate::FieldReader;
#[doc = "Field `ldo18io_bm` writer - "]
pub type Ldo18ioBmW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `ldo18io_cc` reader - "]
pub type Ldo18ioCcR = crate::FieldReader;
#[doc = "Field `ldo18io_cc` writer - "]
pub type Ldo18ioCcW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `ldo18io_ocp_th` reader - "]
pub type Ldo18ioOcpThR = crate::FieldReader;
#[doc = "Field `ldo18io_ocp_th` writer - "]
pub type Ldo18ioOcpThW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `ldo18io_ocp_en` reader - "]
pub type Ldo18ioOcpEnR = crate::BitReader;
#[doc = "Field `ldo18io_ocp_en` writer - "]
pub type Ldo18ioOcpEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ldo18io_pulldown` reader - "]
pub type Ldo18ioPulldownR = crate::BitReader;
#[doc = "Field `ldo18io_pulldown` writer - "]
pub type Ldo18ioPulldownW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ldo18io_pulldown_sel` reader - "]
pub type Ldo18ioPulldownSelR = crate::BitReader;
#[doc = "Field `ldo18io_pulldown_sel` writer - "]
pub type Ldo18ioPulldownSelW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ldo18io_sstart_delay` reader - "]
pub type Ldo18ioSstartDelayR = crate::FieldReader;
#[doc = "Field `ldo18io_sstart_delay` writer - "]
pub type Ldo18ioSstartDelayW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `ldo18io_sstart_en` reader - "]
pub type Ldo18ioSstartEnR = crate::BitReader;
#[doc = "Field `ldo18io_sstart_en` writer - "]
pub type Ldo18ioSstartEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ldo18io_vout_sel` reader - "]
pub type Ldo18ioVoutSelR = crate::FieldReader;
#[doc = "Field `ldo18io_vout_sel` writer - "]
pub type Ldo18ioVoutSelW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `ldo18io_vout_trim` reader - "]
pub type Ldo18ioVoutTrimR = crate::FieldReader;
#[doc = "Field `ldo18io_vout_trim` writer - "]
pub type Ldo18ioVoutTrimW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn pu_ldo18io(&self) -> PuLdo18ioR {
        PuLdo18ioR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn ldo18io_bypass(&self) -> Ldo18ioBypassR {
        Ldo18ioBypassR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn ten_ldo18io(&self) -> TenLdo18ioR {
        TenLdo18ioR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn ldo18io_ocp_out(&self) -> Ldo18ioOcpOutR {
        Ldo18ioOcpOutR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bits 4:6"]
    #[inline(always)]
    pub fn ldo18io_bm(&self) -> Ldo18ioBmR {
        Ldo18ioBmR::new(((self.bits >> 4) & 7) as u8)
    }
    #[doc = "Bits 8:10"]
    #[inline(always)]
    pub fn ldo18io_cc(&self) -> Ldo18ioCcR {
        Ldo18ioCcR::new(((self.bits >> 8) & 7) as u8)
    }
    #[doc = "Bits 12:14"]
    #[inline(always)]
    pub fn ldo18io_ocp_th(&self) -> Ldo18ioOcpThR {
        Ldo18ioOcpThR::new(((self.bits >> 12) & 7) as u8)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn ldo18io_ocp_en(&self) -> Ldo18ioOcpEnR {
        Ldo18ioOcpEnR::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn ldo18io_pulldown(&self) -> Ldo18ioPulldownR {
        Ldo18ioPulldownR::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn ldo18io_pulldown_sel(&self) -> Ldo18ioPulldownSelR {
        Ldo18ioPulldownSelR::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bits 20:22"]
    #[inline(always)]
    pub fn ldo18io_sstart_delay(&self) -> Ldo18ioSstartDelayR {
        Ldo18ioSstartDelayR::new(((self.bits >> 20) & 7) as u8)
    }
    #[doc = "Bit 23"]
    #[inline(always)]
    pub fn ldo18io_sstart_en(&self) -> Ldo18ioSstartEnR {
        Ldo18ioSstartEnR::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bits 24:27"]
    #[inline(always)]
    pub fn ldo18io_vout_sel(&self) -> Ldo18ioVoutSelR {
        Ldo18ioVoutSelR::new(((self.bits >> 24) & 0x0f) as u8)
    }
    #[doc = "Bits 28:31"]
    #[inline(always)]
    pub fn ldo18io_vout_trim(&self) -> Ldo18ioVoutTrimR {
        Ldo18ioVoutTrimR::new(((self.bits >> 28) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn pu_ldo18io(&mut self) -> PuLdo18ioW<'_, Ldo18ioSpec> {
        PuLdo18ioW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn ldo18io_bypass(&mut self) -> Ldo18ioBypassW<'_, Ldo18ioSpec> {
        Ldo18ioBypassW::new(self, 1)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn ten_ldo18io(&mut self) -> TenLdo18ioW<'_, Ldo18ioSpec> {
        TenLdo18ioW::new(self, 2)
    }
    #[doc = "Bits 4:6"]
    #[inline(always)]
    pub fn ldo18io_bm(&mut self) -> Ldo18ioBmW<'_, Ldo18ioSpec> {
        Ldo18ioBmW::new(self, 4)
    }
    #[doc = "Bits 8:10"]
    #[inline(always)]
    pub fn ldo18io_cc(&mut self) -> Ldo18ioCcW<'_, Ldo18ioSpec> {
        Ldo18ioCcW::new(self, 8)
    }
    #[doc = "Bits 12:14"]
    #[inline(always)]
    pub fn ldo18io_ocp_th(&mut self) -> Ldo18ioOcpThW<'_, Ldo18ioSpec> {
        Ldo18ioOcpThW::new(self, 12)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn ldo18io_ocp_en(&mut self) -> Ldo18ioOcpEnW<'_, Ldo18ioSpec> {
        Ldo18ioOcpEnW::new(self, 15)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn ldo18io_pulldown(&mut self) -> Ldo18ioPulldownW<'_, Ldo18ioSpec> {
        Ldo18ioPulldownW::new(self, 16)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn ldo18io_pulldown_sel(&mut self) -> Ldo18ioPulldownSelW<'_, Ldo18ioSpec> {
        Ldo18ioPulldownSelW::new(self, 17)
    }
    #[doc = "Bits 20:22"]
    #[inline(always)]
    pub fn ldo18io_sstart_delay(&mut self) -> Ldo18ioSstartDelayW<'_, Ldo18ioSpec> {
        Ldo18ioSstartDelayW::new(self, 20)
    }
    #[doc = "Bit 23"]
    #[inline(always)]
    pub fn ldo18io_sstart_en(&mut self) -> Ldo18ioSstartEnW<'_, Ldo18ioSpec> {
        Ldo18ioSstartEnW::new(self, 23)
    }
    #[doc = "Bits 24:27"]
    #[inline(always)]
    pub fn ldo18io_vout_sel(&mut self) -> Ldo18ioVoutSelW<'_, Ldo18ioSpec> {
        Ldo18ioVoutSelW::new(self, 24)
    }
    #[doc = "Bits 28:31"]
    #[inline(always)]
    pub fn ldo18io_vout_trim(&mut self) -> Ldo18ioVoutTrimW<'_, Ldo18ioSpec> {
        Ldo18ioVoutTrimW::new(self, 28)
    }
}
#[doc = "ldo18io register\n\nYou can [`read`](crate::Reg::read) this register and get [`ldo18io::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ldo18io::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ldo18ioSpec;
impl crate::RegisterSpec for Ldo18ioSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ldo18io::R`](R) reader structure"]
impl crate::Readable for Ldo18ioSpec {}
#[doc = "`write(|w| ..)` method takes [`ldo18io::W`](W) writer structure"]
impl crate::Writable for Ldo18ioSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ldo18io to value 0x73b0_c330"]
impl crate::Resettable for Ldo18ioSpec {
    const RESET_VALUE: u32 = 0x73b0_c330;
}
