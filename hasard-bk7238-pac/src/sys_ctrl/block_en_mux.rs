#[doc = "Register `block_en_mux` reader"]
pub type R = crate::R<BlockEnMuxSpec>;
#[doc = "Register `block_en_mux` writer"]
pub type W = crate::W<BlockEnMuxSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "block_en_mux register\n\nYou can [`read`](crate::Reg::read) this register and get [`block_en_mux::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`block_en_mux::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct BlockEnMuxSpec;
impl crate::RegisterSpec for BlockEnMuxSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`block_en_mux::R`](R) reader structure"]
impl crate::Readable for BlockEnMuxSpec {}
#[doc = "`write(|w| ..)` method takes [`block_en_mux::W`](W) writer structure"]
impl crate::Writable for BlockEnMuxSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets block_en_mux to value 0"]
impl crate::Resettable for BlockEnMuxSpec {}
