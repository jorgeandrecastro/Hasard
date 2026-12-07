#[doc = "Register `todo` reader"]
pub type R = crate::R<TodoSpec>;
#[doc = "Register `todo` writer"]
pub type W = crate::W<TodoSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "??\n\nYou can [`read`](crate::Reg::read) this register and get [`todo::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`todo::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TodoSpec;
impl crate::RegisterSpec for TodoSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`todo::R`](R) reader structure"]
impl crate::Readable for TodoSpec {}
#[doc = "`write(|w| ..)` method takes [`todo::W`](W) writer structure"]
impl crate::Writable for TodoSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets todo to value 0"]
impl crate::Resettable for TodoSpec {}
