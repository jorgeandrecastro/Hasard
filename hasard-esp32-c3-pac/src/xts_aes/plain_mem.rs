#[doc = "Register `PLAIN_MEM[%s]` reader"]
pub type R = crate::R<PlainMemSpec>;
#[doc = "Register `PLAIN_MEM[%s]` writer"]
pub type W = crate::W<PlainMemSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "The memory that stores plaintext\n\nYou can [`read`](crate::Reg::read) this register and get [`plain_mem::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`plain_mem::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PlainMemSpec;
impl crate::RegisterSpec for PlainMemSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`plain_mem::R`](R) reader structure"]
impl crate::Readable for PlainMemSpec {}
#[doc = "`write(|w| ..)` method takes [`plain_mem::W`](W) writer structure"]
impl crate::Writable for PlainMemSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets PLAIN_MEM[%s] to value 0"]
impl crate::Resettable for PlainMemSpec {}
