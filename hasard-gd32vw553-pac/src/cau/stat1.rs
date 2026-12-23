#[doc = "Register `stat1` reader"]
pub type R = crate::R<Stat1Spec>;
#[doc = "Register `stat1` writer"]
pub type W = crate::W<Stat1Spec>;
#[doc = "Field `ista` reader - < flag set when there is less than 4 words in IN FIFO"]
pub type IstaR = crate::BitReader;
#[doc = "Field `ista` writer - < flag set when there is less than 4 words in IN FIFO"]
pub type IstaW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `osta` reader - < flag set when there is one or more word in OUT FIFO"]
pub type OstaR = crate::BitReader;
#[doc = "Field `osta` writer - < flag set when there is one or more word in OUT FIFO"]
pub type OstaW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - < flag set when there is less than 4 words in IN FIFO"]
    #[inline(always)]
    pub fn ista(&self) -> IstaR {
        IstaR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - < flag set when there is one or more word in OUT FIFO"]
    #[inline(always)]
    pub fn osta(&self) -> OstaR {
        OstaR::new(((self.bits >> 1) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - < flag set when there is less than 4 words in IN FIFO"]
    #[inline(always)]
    pub fn ista(&mut self) -> IstaW<'_, Stat1Spec> {
        IstaW::new(self, 0)
    }
    #[doc = "Bit 1 - < flag set when there is one or more word in OUT FIFO"]
    #[inline(always)]
    pub fn osta(&mut self) -> OstaW<'_, Stat1Spec> {
        OstaW::new(self, 1)
    }
}
#[doc = "< status register 1\n\nYou can [`read`](crate::Reg::read) this register and get [`stat1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`stat1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Stat1Spec;
impl crate::RegisterSpec for Stat1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`stat1::R`](R) reader structure"]
impl crate::Readable for Stat1Spec {}
#[doc = "`write(|w| ..)` method takes [`stat1::W`](W) writer structure"]
impl crate::Writable for Stat1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets stat1 to value 0"]
impl crate::Resettable for Stat1Spec {}
