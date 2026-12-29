#[doc = "Register `EXT_MEM_PMS_LOCK` reader"]
pub type R = crate::R<ExtMemPmsLockSpec>;
#[doc = "Register `EXT_MEM_PMS_LOCK` writer"]
pub type W = crate::W<ExtMemPmsLockSpec>;
#[doc = "Field `EXT_MEM_PMS_LOCK` reader - reg_ext_mem_pms_lock"]
pub type ExtMemPmsLockR = crate::BitReader;
#[doc = "Field `EXT_MEM_PMS_LOCK` writer - reg_ext_mem_pms_lock"]
pub type ExtMemPmsLockW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - reg_ext_mem_pms_lock"]
    #[inline(always)]
    pub fn ext_mem_pms_lock(&self) -> ExtMemPmsLockR {
        ExtMemPmsLockR::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - reg_ext_mem_pms_lock"]
    #[inline(always)]
    pub fn ext_mem_pms_lock(&mut self) -> ExtMemPmsLockW<'_, ExtMemPmsLockSpec> {
        ExtMemPmsLockW::new(self, 0)
    }
}
#[doc = "APB_CTRL_EXT_MEM_PMS_LOCK_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`ext_mem_pms_lock::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ext_mem_pms_lock::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ExtMemPmsLockSpec;
impl crate::RegisterSpec for ExtMemPmsLockSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ext_mem_pms_lock::R`](R) reader structure"]
impl crate::Readable for ExtMemPmsLockSpec {}
#[doc = "`write(|w| ..)` method takes [`ext_mem_pms_lock::W`](W) writer structure"]
impl crate::Writable for ExtMemPmsLockSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets EXT_MEM_PMS_LOCK to value 0"]
impl crate::Resettable for ExtMemPmsLockSpec {}
