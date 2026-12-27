#[doc = "Register `addr_vid_ini` reader"]
pub type R = crate::R<AddrVidIniSpec>;
#[doc = "Register `addr_vid_ini` writer"]
pub type W = crate::W<AddrVidIniSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "addr_vid_ini register\n\nYou can [`read`](crate::Reg::read) this register and get [`addr_vid_ini::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`addr_vid_ini::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct AddrVidIniSpec;
impl crate::RegisterSpec for AddrVidIniSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`addr_vid_ini::R`](R) reader structure"]
impl crate::Readable for AddrVidIniSpec {}
#[doc = "`write(|w| ..)` method takes [`addr_vid_ini::W`](W) writer structure"]
impl crate::Writable for AddrVidIniSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets addr_vid_ini to value 0"]
impl crate::Resettable for AddrVidIniSpec {}
