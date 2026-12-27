#[doc = "Register `sw_dat` reader"]
pub type R = crate::R<SwDatSpec>;
#[doc = "Register `sw_dat` writer"]
pub type W = crate::W<SwDatSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "sw_dat register\n\nYou can [`read`](crate::Reg::read) this register and get [`sw_dat::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`sw_dat::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SwDatSpec;
impl crate::RegisterSpec for SwDatSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`sw_dat::R`](R) reader structure"]
impl crate::Readable for SwDatSpec {}
#[doc = "`write(|w| ..)` method takes [`sw_dat::W`](W) writer structure"]
impl crate::Writable for SwDatSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets sw_dat to value 0"]
impl crate::Resettable for SwDatSpec {}
