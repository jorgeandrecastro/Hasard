#[doc = "Register `PKT_THRES` reader"]
pub type R = crate::R<PktThresSpec>;
#[doc = "Register `PKT_THRES` writer"]
pub type W = crate::W<PktThresSpec>;
#[doc = "Field `PKT_THRS` reader - a"]
pub type PktThrsR = crate::FieldReader<u16>;
#[doc = "Field `PKT_THRS` writer - a"]
pub type PktThrsW<'a, REG> = crate::FieldWriter<'a, REG, 13, u16>;
impl R {
    #[doc = "Bits 0:12 - a"]
    #[inline(always)]
    pub fn pkt_thrs(&self) -> PktThrsR {
        PktThrsR::new((self.bits & 0x1fff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:12 - a"]
    #[inline(always)]
    pub fn pkt_thrs(&mut self) -> PktThrsW<'_, PktThresSpec> {
        PktThrsW::new(self, 0)
    }
}
#[doc = "a\n\nYou can [`read`](crate::Reg::read) this register and get [`pkt_thres::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pkt_thres::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PktThresSpec;
impl crate::RegisterSpec for PktThresSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pkt_thres::R`](R) reader structure"]
impl crate::Readable for PktThresSpec {}
#[doc = "`write(|w| ..)` method takes [`pkt_thres::W`](W) writer structure"]
impl crate::Writable for PktThresSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets PKT_THRES to value 0x80"]
impl crate::Resettable for PktThresSpec {
    const RESET_VALUE: u32 = 0x80;
}
