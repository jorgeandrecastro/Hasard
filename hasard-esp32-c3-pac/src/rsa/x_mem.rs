#[doc = "Register `X_MEM[%s]` reader"]
pub type R = crate::R<XMemSpec>;
#[doc = "Register `X_MEM[%s]` writer"]
pub type W = crate::W<XMemSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "The memory that stores X\n\nYou can [`read`](crate::Reg::read) this register and get [`x_mem::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`x_mem::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct XMemSpec;
impl crate::RegisterSpec for XMemSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`x_mem::R`](R) reader structure"]
impl crate::Readable for XMemSpec {}
#[doc = "`write(|w| ..)` method takes [`x_mem::W`](W) writer structure"]
impl crate::Writable for XMemSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets X_MEM[%s] to value 0"]
impl crate::Resettable for XMemSpec {}
