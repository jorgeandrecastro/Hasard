#[doc = "Register `ROM_TABLE` reader"]
pub type R = crate::R<RomTableSpec>;
#[doc = "Register `ROM_TABLE` writer"]
pub type W = crate::W<RomTableSpec>;
#[doc = "Field `ROM_TABLE` reader - rom_table"]
pub type RomTableR = crate::FieldReader<u32>;
#[doc = "Field `ROM_TABLE` writer - rom_table"]
pub type RomTableW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - rom_table"]
    #[inline(always)]
    pub fn rom_table(&self) -> RomTableR {
        RomTableR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - rom_table"]
    #[inline(always)]
    pub fn rom_table(&mut self) -> RomTableW<'_, RomTableSpec> {
        RomTableW::new(self, 0)
    }
}
#[doc = "SENSITIVE_ROM_TABLE_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`rom_table::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rom_table::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RomTableSpec;
impl crate::RegisterSpec for RomTableSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rom_table::R`](R) reader structure"]
impl crate::Readable for RomTableSpec {}
#[doc = "`write(|w| ..)` method takes [`rom_table::W`](W) writer structure"]
impl crate::Writable for RomTableSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ROM_TABLE to value 0"]
impl crate::Resettable for RomTableSpec {}
