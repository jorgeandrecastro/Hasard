#[doc = "Register `ICACHE_LOCK_CTRL` reader"]
pub type R = crate::R<IcacheLockCtrlSpec>;
#[doc = "Register `ICACHE_LOCK_CTRL` writer"]
pub type W = crate::W<IcacheLockCtrlSpec>;
#[doc = "Field `ICACHE_LOCK_ENA` reader - The bit is used to enable lock operation. It will be cleared by hardware after lock operation done."]
pub type IcacheLockEnaR = crate::BitReader;
#[doc = "Field `ICACHE_LOCK_ENA` writer - The bit is used to enable lock operation. It will be cleared by hardware after lock operation done."]
pub type IcacheLockEnaW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ICACHE_UNLOCK_ENA` reader - The bit is used to enable unlock operation. It will be cleared by hardware after unlock operation done."]
pub type IcacheUnlockEnaR = crate::BitReader;
#[doc = "Field `ICACHE_UNLOCK_ENA` writer - The bit is used to enable unlock operation. It will be cleared by hardware after unlock operation done."]
pub type IcacheUnlockEnaW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ICACHE_LOCK_DONE` reader - The bit is used to indicate unlock/lock operation is finished."]
pub type IcacheLockDoneR = crate::BitReader;
impl R {
    #[doc = "Bit 0 - The bit is used to enable lock operation. It will be cleared by hardware after lock operation done."]
    #[inline(always)]
    pub fn icache_lock_ena(&self) -> IcacheLockEnaR {
        IcacheLockEnaR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - The bit is used to enable unlock operation. It will be cleared by hardware after unlock operation done."]
    #[inline(always)]
    pub fn icache_unlock_ena(&self) -> IcacheUnlockEnaR {
        IcacheUnlockEnaR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - The bit is used to indicate unlock/lock operation is finished."]
    #[inline(always)]
    pub fn icache_lock_done(&self) -> IcacheLockDoneR {
        IcacheLockDoneR::new(((self.bits >> 2) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - The bit is used to enable lock operation. It will be cleared by hardware after lock operation done."]
    #[inline(always)]
    pub fn icache_lock_ena(&mut self) -> IcacheLockEnaW<'_, IcacheLockCtrlSpec> {
        IcacheLockEnaW::new(self, 0)
    }
    #[doc = "Bit 1 - The bit is used to enable unlock operation. It will be cleared by hardware after unlock operation done."]
    #[inline(always)]
    pub fn icache_unlock_ena(&mut self) -> IcacheUnlockEnaW<'_, IcacheLockCtrlSpec> {
        IcacheUnlockEnaW::new(self, 1)
    }
}
#[doc = "This description will be updated in the near future.\n\nYou can [`read`](crate::Reg::read) this register and get [`icache_lock_ctrl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`icache_lock_ctrl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IcacheLockCtrlSpec;
impl crate::RegisterSpec for IcacheLockCtrlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`icache_lock_ctrl::R`](R) reader structure"]
impl crate::Readable for IcacheLockCtrlSpec {}
#[doc = "`write(|w| ..)` method takes [`icache_lock_ctrl::W`](W) writer structure"]
impl crate::Writable for IcacheLockCtrlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ICACHE_LOCK_CTRL to value 0x04"]
impl crate::Resettable for IcacheLockCtrlSpec {
    const RESET_VALUE: u32 = 0x04;
}
