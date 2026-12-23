#[doc = "Register `tcfg` reader"]
pub type R = crate::R<TcfgSpec>;
#[doc = "Register `tcfg` writer"]
pub type W = crate::W<TcfgSpec>;
#[doc = "Field `instruction` reader - < command information to be send to the flash memory"]
pub type InstructionR = crate::FieldReader;
#[doc = "Field `instruction` writer - < command information to be send to the flash memory"]
pub type InstructionW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `imod` reader - < instruction mode"]
pub type ImodR = crate::FieldReader;
#[doc = "Field `imod` writer - < instruction mode"]
pub type ImodW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `addrmod` reader - < address mode"]
pub type AddrmodR = crate::FieldReader;
#[doc = "Field `addrmod` writer - < address mode"]
pub type AddrmodW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `addrsz` reader - < address size"]
pub type AddrszR = crate::FieldReader;
#[doc = "Field `addrsz` writer - < address size"]
pub type AddrszW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `altemod` reader - < alternate bytes mode"]
pub type AltemodR = crate::FieldReader;
#[doc = "Field `altemod` writer - < alternate bytes mode"]
pub type AltemodW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `altesz` reader - < alternate bytes size"]
pub type AlteszR = crate::FieldReader;
#[doc = "Field `altesz` writer - < alternate bytes size"]
pub type AlteszW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `dumyc` reader - < number of dummy cycles"]
pub type DumycR = crate::FieldReader;
#[doc = "Field `dumyc` writer - < number of dummy cycles"]
pub type DumycW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Field `datamod` reader - < data mode"]
pub type DatamodR = crate::FieldReader;
#[doc = "Field `datamod` writer - < data mode"]
pub type DatamodW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `fmod` reader - < functional mode"]
pub type FmodR = crate::FieldReader;
#[doc = "Field `fmod` writer - < functional mode"]
pub type FmodW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `sioo` reader - < send instruction only once"]
pub type SiooR = crate::BitReader;
#[doc = "Field `sioo` writer - < send instruction only once"]
pub type SiooW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:7 - < command information to be send to the flash memory"]
    #[inline(always)]
    pub fn instruction(&self) -> InstructionR {
        InstructionR::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:9 - < instruction mode"]
    #[inline(always)]
    pub fn imod(&self) -> ImodR {
        ImodR::new(((self.bits >> 8) & 3) as u8)
    }
    #[doc = "Bits 10:11 - < address mode"]
    #[inline(always)]
    pub fn addrmod(&self) -> AddrmodR {
        AddrmodR::new(((self.bits >> 10) & 3) as u8)
    }
    #[doc = "Bits 12:13 - < address size"]
    #[inline(always)]
    pub fn addrsz(&self) -> AddrszR {
        AddrszR::new(((self.bits >> 12) & 3) as u8)
    }
    #[doc = "Bits 14:15 - < alternate bytes mode"]
    #[inline(always)]
    pub fn altemod(&self) -> AltemodR {
        AltemodR::new(((self.bits >> 14) & 3) as u8)
    }
    #[doc = "Bits 16:17 - < alternate bytes size"]
    #[inline(always)]
    pub fn altesz(&self) -> AlteszR {
        AlteszR::new(((self.bits >> 16) & 3) as u8)
    }
    #[doc = "Bits 18:22 - < number of dummy cycles"]
    #[inline(always)]
    pub fn dumyc(&self) -> DumycR {
        DumycR::new(((self.bits >> 18) & 0x1f) as u8)
    }
    #[doc = "Bits 24:25 - < data mode"]
    #[inline(always)]
    pub fn datamod(&self) -> DatamodR {
        DatamodR::new(((self.bits >> 24) & 3) as u8)
    }
    #[doc = "Bits 26:27 - < functional mode"]
    #[inline(always)]
    pub fn fmod(&self) -> FmodR {
        FmodR::new(((self.bits >> 26) & 3) as u8)
    }
    #[doc = "Bit 28 - < send instruction only once"]
    #[inline(always)]
    pub fn sioo(&self) -> SiooR {
        SiooR::new(((self.bits >> 28) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:7 - < command information to be send to the flash memory"]
    #[inline(always)]
    pub fn instruction(&mut self) -> InstructionW<'_, TcfgSpec> {
        InstructionW::new(self, 0)
    }
    #[doc = "Bits 8:9 - < instruction mode"]
    #[inline(always)]
    pub fn imod(&mut self) -> ImodW<'_, TcfgSpec> {
        ImodW::new(self, 8)
    }
    #[doc = "Bits 10:11 - < address mode"]
    #[inline(always)]
    pub fn addrmod(&mut self) -> AddrmodW<'_, TcfgSpec> {
        AddrmodW::new(self, 10)
    }
    #[doc = "Bits 12:13 - < address size"]
    #[inline(always)]
    pub fn addrsz(&mut self) -> AddrszW<'_, TcfgSpec> {
        AddrszW::new(self, 12)
    }
    #[doc = "Bits 14:15 - < alternate bytes mode"]
    #[inline(always)]
    pub fn altemod(&mut self) -> AltemodW<'_, TcfgSpec> {
        AltemodW::new(self, 14)
    }
    #[doc = "Bits 16:17 - < alternate bytes size"]
    #[inline(always)]
    pub fn altesz(&mut self) -> AlteszW<'_, TcfgSpec> {
        AlteszW::new(self, 16)
    }
    #[doc = "Bits 18:22 - < number of dummy cycles"]
    #[inline(always)]
    pub fn dumyc(&mut self) -> DumycW<'_, TcfgSpec> {
        DumycW::new(self, 18)
    }
    #[doc = "Bits 24:25 - < data mode"]
    #[inline(always)]
    pub fn datamod(&mut self) -> DatamodW<'_, TcfgSpec> {
        DatamodW::new(self, 24)
    }
    #[doc = "Bits 26:27 - < functional mode"]
    #[inline(always)]
    pub fn fmod(&mut self) -> FmodW<'_, TcfgSpec> {
        FmodW::new(self, 26)
    }
    #[doc = "Bit 28 - < send instruction only once"]
    #[inline(always)]
    pub fn sioo(&mut self) -> SiooW<'_, TcfgSpec> {
        SiooW::new(self, 28)
    }
}
#[doc = "< QSPI transfer configuration register\n\nYou can [`read`](crate::Reg::read) this register and get [`tcfg::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tcfg::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TcfgSpec;
impl crate::RegisterSpec for TcfgSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`tcfg::R`](R) reader structure"]
impl crate::Readable for TcfgSpec {}
#[doc = "`write(|w| ..)` method takes [`tcfg::W`](W) writer structure"]
impl crate::Writable for TcfgSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets tcfg to value 0"]
impl crate::Resettable for TcfgSpec {}
