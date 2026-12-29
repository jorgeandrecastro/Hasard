#[doc = "Register `ROM_TABLE_LOCK` reader"]
pub type R = crate::R<RomTableLockSpec>;
#[doc = "Register `ROM_TABLE_LOCK` writer"]
pub type W = crate::W<RomTableLockSpec>;
#[doc = "Field `ROM_TABLE_LOCK` reader - rom_table_lock"]
pub type RomTableLockR = crate::BitReader;
#[doc = "Field `ROM_TABLE_LOCK` writer - rom_table_lock"]
pub type RomTableLockW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - rom_table_lock"]
    #[inline(always)]
    pub fn rom_table_lock(&self) -> RomTableLockR {
        RomTableLockR::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - rom_table_lock"]
    #[inline(always)]
    pub fn rom_table_lock(&mut self) -> RomTableLockW<'_, RomTableLockSpec> {
        RomTableLockW::new(self, 0)
    }
}
#[doc = "SENSITIVE_ROM_TABLE_LOCK_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`rom_table_lock::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rom_table_lock::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RomTableLockSpec;
impl crate::RegisterSpec for RomTableLockSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rom_table_lock::R`](R) reader structure"]
impl crate::Readable for RomTableLockSpec {}
#[doc = "`write(|w| ..)` method takes [`rom_table_lock::W`](W) writer structure"]
impl crate::Writable for RomTableLockSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ROM_TABLE_LOCK to value 0"]
impl crate::Resettable for RomTableLockSpec {}
