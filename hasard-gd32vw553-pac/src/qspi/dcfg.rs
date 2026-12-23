#[doc = "Register `dcfg` reader"]
pub type R = crate::R<DcfgSpec>;
#[doc = "Register `dcfg` writer"]
pub type W = crate::W<DcfgSpec>;
#[doc = "Field `ckmod` reader - < this bit indicates the sck level when qspi is free"]
pub type CkmodR = crate::BitReader;
#[doc = "Field `ckmod` writer - < this bit indicates the sck level when qspi is free"]
pub type CkmodW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `cshc` reader - < chip select high cycle"]
pub type CshcR = crate::FieldReader;
#[doc = "Field `cshc` writer - < chip select high cycle"]
pub type CshcW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `fmsz` reader - < flash memory size"]
pub type FmszR = crate::FieldReader;
#[doc = "Field `fmsz` writer - < flash memory size"]
pub type FmszW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
impl R {
    #[doc = "Bit 0 - < this bit indicates the sck level when qspi is free"]
    #[inline(always)]
    pub fn ckmod(&self) -> CkmodR {
        CkmodR::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 8:10 - < chip select high cycle"]
    #[inline(always)]
    pub fn cshc(&self) -> CshcR {
        CshcR::new(((self.bits >> 8) & 7) as u8)
    }
    #[doc = "Bits 16:20 - < flash memory size"]
    #[inline(always)]
    pub fn fmsz(&self) -> FmszR {
        FmszR::new(((self.bits >> 16) & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Bit 0 - < this bit indicates the sck level when qspi is free"]
    #[inline(always)]
    pub fn ckmod(&mut self) -> CkmodW<'_, DcfgSpec> {
        CkmodW::new(self, 0)
    }
    #[doc = "Bits 8:10 - < chip select high cycle"]
    #[inline(always)]
    pub fn cshc(&mut self) -> CshcW<'_, DcfgSpec> {
        CshcW::new(self, 8)
    }
    #[doc = "Bits 16:20 - < flash memory size"]
    #[inline(always)]
    pub fn fmsz(&mut self) -> FmszW<'_, DcfgSpec> {
        FmszW::new(self, 16)
    }
}
#[doc = "< QSPI device configuration register\n\nYou can [`read`](crate::Reg::read) this register and get [`dcfg::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dcfg::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DcfgSpec;
impl crate::RegisterSpec for DcfgSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dcfg::R`](R) reader structure"]
impl crate::Readable for DcfgSpec {}
#[doc = "`write(|w| ..)` method takes [`dcfg::W`](W) writer structure"]
impl crate::Writable for DcfgSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets dcfg to value 0"]
impl crate::Resettable for DcfgSpec {}
