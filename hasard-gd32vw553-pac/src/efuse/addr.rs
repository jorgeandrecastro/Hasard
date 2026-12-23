#[doc = "Register `addr` reader"]
pub type R = crate::R<AddrSpec>;
#[doc = "Register `addr` writer"]
pub type W = crate::W<AddrSpec>;
#[doc = "Field `efaddr` reader - < read or write EFUSE data start address"]
pub type EfaddrR = crate::FieldReader;
#[doc = "Field `efaddr` writer - < read or write EFUSE data start address"]
pub type EfaddrW<'a, REG> = crate::FieldWriter<'a, REG, 6>;
#[doc = "Field `efsize` reader - < read or write EFUSE data size"]
pub type EfsizeR = crate::FieldReader;
#[doc = "Field `efsize` writer - < read or write EFUSE data size"]
pub type EfsizeW<'a, REG> = crate::FieldWriter<'a, REG, 6>;
impl R {
    #[doc = "Bits 0:5 - < read or write EFUSE data start address"]
    #[inline(always)]
    pub fn efaddr(&self) -> EfaddrR {
        EfaddrR::new((self.bits & 0x3f) as u8)
    }
    #[doc = "Bits 8:13 - < read or write EFUSE data size"]
    #[inline(always)]
    pub fn efsize(&self) -> EfsizeR {
        EfsizeR::new(((self.bits >> 8) & 0x3f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:5 - < read or write EFUSE data start address"]
    #[inline(always)]
    pub fn efaddr(&mut self) -> EfaddrW<'_, AddrSpec> {
        EfaddrW::new(self, 0)
    }
    #[doc = "Bits 8:13 - < read or write EFUSE data size"]
    #[inline(always)]
    pub fn efsize(&mut self) -> EfsizeW<'_, AddrSpec> {
        EfsizeW::new(self, 8)
    }
}
#[doc = "< EFUSE address register\n\nYou can [`read`](crate::Reg::read) this register and get [`addr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`addr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct AddrSpec;
impl crate::RegisterSpec for AddrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`addr::R`](R) reader structure"]
impl crate::Readable for AddrSpec {}
#[doc = "`write(|w| ..)` method takes [`addr::W`](W) writer structure"]
impl crate::Writable for AddrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets addr to value 0"]
impl crate::Resettable for AddrSpec {}
