#[doc = "Register `config` reader"]
pub type R = crate::R<ConfigSpec>;
#[doc = "Register `config` writer"]
pub type W = crate::W<ConfigSpec>;
#[doc = "Write 1 to clear internal checksum states\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Clear {
    #[doc = "1: Write 1 to clear internal states"]
    Clear = 1,
}
impl From<Clear> for bool {
    #[inline(always)]
    fn from(variant: Clear) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `clear` writer - Write 1 to clear internal checksum states"]
pub type ClearW<'a, REG> = crate::BitWriter<'a, REG, Clear>;
impl<'a, REG> ClearW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Write 1 to clear internal states"]
    #[inline(always)]
    pub fn clear(self) -> &'a mut crate::W<REG> {
        self.variant(Clear::Clear)
    }
}
#[doc = "Sets endian of input data\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Endian {
    #[doc = "0: Little endian"]
    Little = 0,
    #[doc = "1: Big endian"]
    Big = 1,
}
impl From<Endian> for bool {
    #[inline(always)]
    fn from(variant: Endian) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `endian` reader - Sets endian of input data"]
pub type EndianR = crate::BitReader<Endian>;
impl EndianR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Endian {
        match self.bits {
            false => Endian::Little,
            true => Endian::Big,
        }
    }
    #[doc = "Little endian"]
    #[inline(always)]
    pub fn is_little(&self) -> bool {
        *self == Endian::Little
    }
    #[doc = "Big endian"]
    #[inline(always)]
    pub fn is_big(&self) -> bool {
        *self == Endian::Big
    }
}
#[doc = "Field `endian` writer - Sets endian of input data"]
pub type EndianW<'a, REG> = crate::BitWriter<'a, REG, Endian>;
impl<'a, REG> EndianW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Little endian"]
    #[inline(always)]
    pub fn little(self) -> &'a mut crate::W<REG> {
        self.variant(Endian::Little)
    }
    #[doc = "Big endian"]
    #[inline(always)]
    pub fn big(self) -> &'a mut crate::W<REG> {
        self.variant(Endian::Big)
    }
}
impl R {
    #[doc = "Bit 1 - Sets endian of input data"]
    #[inline(always)]
    pub fn endian(&self) -> EndianR {
        EndianR::new(((self.bits >> 1) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Write 1 to clear internal checksum states"]
    #[inline(always)]
    pub fn clear(&mut self) -> ClearW<'_, ConfigSpec> {
        ClearW::new(self, 0)
    }
    #[doc = "Bit 1 - Sets endian of input data"]
    #[inline(always)]
    pub fn endian(&mut self) -> EndianW<'_, ConfigSpec> {
        EndianW::new(self, 1)
    }
}
#[doc = "Configuration register\n\nYou can [`read`](crate::Reg::read) this register and get [`config::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`config::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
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
