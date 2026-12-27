#[doc = "Register `config` reader"]
pub type R = crate::R<ConfigSpec>;
#[doc = "Register `config` writer"]
pub type W = crate::W<ConfigSpec>;
#[doc = "Field `i2c2_idle_cr` reader - "]
pub type I2c2IdleCrR = crate::FieldReader;
#[doc = "Field `i2c2_idle_cr` writer - "]
pub type I2c2IdleCrW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `i2c2_scl_cr` reader - "]
pub type I2c2SclCrR = crate::FieldReader;
#[doc = "Field `i2c2_scl_cr` writer - "]
pub type I2c2SclCrW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `i2c2_freq_div` reader - "]
pub type I2c2FreqDivR = crate::FieldReader<u16>;
#[doc = "Field `i2c2_freq_div` writer - "]
pub type I2c2FreqDivW<'a, REG> = crate::FieldWriter<'a, REG, 10, u16>;
#[doc = "Field `i2c2_slv_addr` reader - "]
pub type I2c2SlvAddrR = crate::FieldReader<u16>;
#[doc = "Field `i2c2_slv_addr` writer - "]
pub type I2c2SlvAddrW<'a, REG> = crate::FieldWriter<'a, REG, 10, u16>;
#[doc = "Field `i2c2_smb_cs` reader - "]
pub type I2c2SmbCsR = crate::FieldReader;
#[doc = "Field `i2c2_smb_cs` writer - "]
pub type I2c2SmbCsW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `i2c2_smb_toe` reader - "]
pub type I2c2SmbToeR = crate::BitReader;
#[doc = "Field `i2c2_smb_toe` writer - "]
pub type I2c2SmbToeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `i2c2_smb_fte` reader - "]
pub type I2c2SmbFteR = crate::BitReader;
#[doc = "Field `i2c2_smb_fte` writer - "]
pub type I2c2SmbFteW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `i2c2_inh` reader - "]
pub type I2c2InhR = crate::BitReader;
#[doc = "Field `i2c2_inh` writer - "]
pub type I2c2InhW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `i2c2_ensmb` reader - "]
pub type I2c2EnsmbR = crate::BitReader;
#[doc = "Field `i2c2_ensmb` writer - "]
pub type I2c2EnsmbW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:2"]
    #[inline(always)]
    pub fn i2c2_idle_cr(&self) -> I2c2IdleCrR {
        I2c2IdleCrR::new((self.bits & 7) as u8)
    }
    #[doc = "Bits 3:5"]
    #[inline(always)]
    pub fn i2c2_scl_cr(&self) -> I2c2SclCrR {
        I2c2SclCrR::new(((self.bits >> 3) & 7) as u8)
    }
    #[doc = "Bits 6:15"]
    #[inline(always)]
    pub fn i2c2_freq_div(&self) -> I2c2FreqDivR {
        I2c2FreqDivR::new(((self.bits >> 6) & 0x03ff) as u16)
    }
    #[doc = "Bits 16:25"]
    #[inline(always)]
    pub fn i2c2_slv_addr(&self) -> I2c2SlvAddrR {
        I2c2SlvAddrR::new(((self.bits >> 16) & 0x03ff) as u16)
    }
    #[doc = "Bits 26:27"]
    #[inline(always)]
    pub fn i2c2_smb_cs(&self) -> I2c2SmbCsR {
        I2c2SmbCsR::new(((self.bits >> 26) & 3) as u8)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn i2c2_smb_toe(&self) -> I2c2SmbToeR {
        I2c2SmbToeR::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29"]
    #[inline(always)]
    pub fn i2c2_smb_fte(&self) -> I2c2SmbFteR {
        I2c2SmbFteR::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30"]
    #[inline(always)]
    pub fn i2c2_inh(&self) -> I2c2InhR {
        I2c2InhR::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn i2c2_ensmb(&self) -> I2c2EnsmbR {
        I2c2EnsmbR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:2"]
    #[inline(always)]
    pub fn i2c2_idle_cr(&mut self) -> I2c2IdleCrW<'_, ConfigSpec> {
        I2c2IdleCrW::new(self, 0)
    }
    #[doc = "Bits 3:5"]
    #[inline(always)]
    pub fn i2c2_scl_cr(&mut self) -> I2c2SclCrW<'_, ConfigSpec> {
        I2c2SclCrW::new(self, 3)
    }
    #[doc = "Bits 6:15"]
    #[inline(always)]
    pub fn i2c2_freq_div(&mut self) -> I2c2FreqDivW<'_, ConfigSpec> {
        I2c2FreqDivW::new(self, 6)
    }
    #[doc = "Bits 16:25"]
    #[inline(always)]
    pub fn i2c2_slv_addr(&mut self) -> I2c2SlvAddrW<'_, ConfigSpec> {
        I2c2SlvAddrW::new(self, 16)
    }
    #[doc = "Bits 26:27"]
    #[inline(always)]
    pub fn i2c2_smb_cs(&mut self) -> I2c2SmbCsW<'_, ConfigSpec> {
        I2c2SmbCsW::new(self, 26)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn i2c2_smb_toe(&mut self) -> I2c2SmbToeW<'_, ConfigSpec> {
        I2c2SmbToeW::new(self, 28)
    }
    #[doc = "Bit 29"]
    #[inline(always)]
    pub fn i2c2_smb_fte(&mut self) -> I2c2SmbFteW<'_, ConfigSpec> {
        I2c2SmbFteW::new(self, 29)
    }
    #[doc = "Bit 30"]
    #[inline(always)]
    pub fn i2c2_inh(&mut self) -> I2c2InhW<'_, ConfigSpec> {
        I2c2InhW::new(self, 30)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn i2c2_ensmb(&mut self) -> I2c2EnsmbW<'_, ConfigSpec> {
        I2c2EnsmbW::new(self, 31)
    }
}
#[doc = "config register\n\nYou can [`read`](crate::Reg::read) this register and get [`config::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`config::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ConfigSpec;
impl crate::RegisterSpec for ConfigSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`config::R`](R) reader structure"]
impl crate::Readable for ConfigSpec {}
#[doc = "`write(|w| ..)` method takes [`config::W`](W) writer structure"]
impl crate::Writable for ConfigSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets config to value 0"]
impl crate::Resettable for ConfigSpec {}
