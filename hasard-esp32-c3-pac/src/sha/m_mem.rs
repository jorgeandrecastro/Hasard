#[doc = "Register `M_MEM[%s]` reader"]
pub type R = crate::R<MMemSpec>;
#[doc = "Register `M_MEM[%s]` writer"]
pub type W = crate::W<MMemSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "Sha M memory which contains message.\n\nYou can [`read`](crate::Reg::read) this register and get [`m_mem::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`m_mem::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct MMemSpec;
impl crate::RegisterSpec for MMemSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`m_mem::R`](R) reader structure"]
impl crate::Readable for MMemSpec {}
#[doc = "`write(|w| ..)` method takes [`m_mem::W`](W) writer structure"]
impl crate::Writable for MMemSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets M_MEM[%s] to value 0"]
impl crate::Resettable for MMemSpec {}
