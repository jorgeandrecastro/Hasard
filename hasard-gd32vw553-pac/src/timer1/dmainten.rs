#[doc = "Register `dmainten` reader"]
pub type R = crate::R<DmaintenSpec>;
#[doc = "Register `dmainten` writer"]
pub type W = crate::W<DmaintenSpec>;
#[doc = "Field `upie` reader - < update interrupt enable"]
pub type UpieR = crate::BitReader;
#[doc = "Field `upie` writer - < update interrupt enable"]
pub type UpieW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ch0ie` reader - < channel 0 capture/compare interrupt enable"]
pub type Ch0ieR = crate::BitReader;
#[doc = "Field `ch0ie` writer - < channel 0 capture/compare interrupt enable"]
pub type Ch0ieW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ch1ie` reader - < channel 1 capture/compare interrupt enable"]
pub type Ch1ieR = crate::BitReader;
#[doc = "Field `ch1ie` writer - < channel 1 capture/compare interrupt enable"]
pub type Ch1ieW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ch2ie` reader - < channel 2 capture/compare interrupt enable"]
pub type Ch2ieR = crate::BitReader;
#[doc = "Field `ch2ie` writer - < channel 2 capture/compare interrupt enable"]
pub type Ch2ieW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ch3ie` reader - < channel 3 capture/compare interrupt enable"]
pub type Ch3ieR = crate::BitReader;
#[doc = "Field `ch3ie` writer - < channel 3 capture/compare interrupt enable"]
pub type Ch3ieW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `cmtie` reader - < commutation interrupt request enable"]
pub type CmtieR = crate::BitReader;
#[doc = "Field `cmtie` writer - < commutation interrupt request enable"]
pub type CmtieW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `trgie` reader - < trigger interrupt enable"]
pub type TrgieR = crate::BitReader;
#[doc = "Field `trgie` writer - < trigger interrupt enable"]
pub type TrgieW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `brkie` reader - < break interrupt enable"]
pub type BrkieR = crate::BitReader;
#[doc = "Field `brkie` writer - < break interrupt enable"]
pub type BrkieW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `upden` reader - < update DMA request enable"]
pub type UpdenR = crate::BitReader;
#[doc = "Field `upden` writer - < update DMA request enable"]
pub type UpdenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ch0den` reader - < channel 0 capture/compare DMA request enable"]
pub type Ch0denR = crate::BitReader;
#[doc = "Field `ch0den` writer - < channel 0 capture/compare DMA request enable"]
pub type Ch0denW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ch1den` reader - < channel 1 capture/compare DMA request enable"]
pub type Ch1denR = crate::BitReader;
#[doc = "Field `ch1den` writer - < channel 1 capture/compare DMA request enable"]
pub type Ch1denW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ch2den` reader - < channel 2 capture/compare DMA request enable"]
pub type Ch2denR = crate::BitReader;
#[doc = "Field `ch2den` writer - < channel 2 capture/compare DMA request enable"]
pub type Ch2denW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ch3den` reader - < channel 3 capture/compare DMA request enable"]
pub type Ch3denR = crate::BitReader;
#[doc = "Field `ch3den` writer - < channel 3 capture/compare DMA request enable"]
pub type Ch3denW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `cmtden` reader - < commutation DMA request enable"]
pub type CmtdenR = crate::BitReader;
#[doc = "Field `cmtden` writer - < commutation DMA request enable"]
pub type CmtdenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `trgden` reader - < trigger DMA request enable"]
pub type TrgdenR = crate::BitReader;
#[doc = "Field `trgden` writer - < trigger DMA request enable"]
pub type TrgdenW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - < update interrupt enable"]
    #[inline(always)]
    pub fn upie(&self) -> UpieR {
        UpieR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - < channel 0 capture/compare interrupt enable"]
    #[inline(always)]
    pub fn ch0ie(&self) -> Ch0ieR {
        Ch0ieR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - < channel 1 capture/compare interrupt enable"]
    #[inline(always)]
    pub fn ch1ie(&self) -> Ch1ieR {
        Ch1ieR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - < channel 2 capture/compare interrupt enable"]
    #[inline(always)]
    pub fn ch2ie(&self) -> Ch2ieR {
        Ch2ieR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - < channel 3 capture/compare interrupt enable"]
    #[inline(always)]
    pub fn ch3ie(&self) -> Ch3ieR {
        Ch3ieR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - < commutation interrupt request enable"]
    #[inline(always)]
    pub fn cmtie(&self) -> CmtieR {
        CmtieR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - < trigger interrupt enable"]
    #[inline(always)]
    pub fn trgie(&self) -> TrgieR {
        TrgieR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - < break interrupt enable"]
    #[inline(always)]
    pub fn brkie(&self) -> BrkieR {
        BrkieR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - < update DMA request enable"]
    #[inline(always)]
    pub fn upden(&self) -> UpdenR {
        UpdenR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - < channel 0 capture/compare DMA request enable"]
    #[inline(always)]
    pub fn ch0den(&self) -> Ch0denR {
        Ch0denR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - < channel 1 capture/compare DMA request enable"]
    #[inline(always)]
    pub fn ch1den(&self) -> Ch1denR {
        Ch1denR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - < channel 2 capture/compare DMA request enable"]
    #[inline(always)]
    pub fn ch2den(&self) -> Ch2denR {
        Ch2denR::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - < channel 3 capture/compare DMA request enable"]
    #[inline(always)]
    pub fn ch3den(&self) -> Ch3denR {
        Ch3denR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - < commutation DMA request enable"]
    #[inline(always)]
    pub fn cmtden(&self) -> CmtdenR {
        CmtdenR::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - < trigger DMA request enable"]
    #[inline(always)]
    pub fn trgden(&self) -> TrgdenR {
        TrgdenR::new(((self.bits >> 14) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - < update interrupt enable"]
    #[inline(always)]
    pub fn upie(&mut self) -> UpieW<'_, DmaintenSpec> {
        UpieW::new(self, 0)
    }
    #[doc = "Bit 1 - < channel 0 capture/compare interrupt enable"]
    #[inline(always)]
    pub fn ch0ie(&mut self) -> Ch0ieW<'_, DmaintenSpec> {
        Ch0ieW::new(self, 1)
    }
    #[doc = "Bit 2 - < channel 1 capture/compare interrupt enable"]
    #[inline(always)]
    pub fn ch1ie(&mut self) -> Ch1ieW<'_, DmaintenSpec> {
        Ch1ieW::new(self, 2)
    }
    #[doc = "Bit 3 - < channel 2 capture/compare interrupt enable"]
    #[inline(always)]
    pub fn ch2ie(&mut self) -> Ch2ieW<'_, DmaintenSpec> {
        Ch2ieW::new(self, 3)
    }
    #[doc = "Bit 4 - < channel 3 capture/compare interrupt enable"]
    #[inline(always)]
    pub fn ch3ie(&mut self) -> Ch3ieW<'_, DmaintenSpec> {
        Ch3ieW::new(self, 4)
    }
    #[doc = "Bit 5 - < commutation interrupt request enable"]
    #[inline(always)]
    pub fn cmtie(&mut self) -> CmtieW<'_, DmaintenSpec> {
        CmtieW::new(self, 5)
    }
    #[doc = "Bit 6 - < trigger interrupt enable"]
    #[inline(always)]
    pub fn trgie(&mut self) -> TrgieW<'_, DmaintenSpec> {
        TrgieW::new(self, 6)
    }
    #[doc = "Bit 7 - < break interrupt enable"]
    #[inline(always)]
    pub fn brkie(&mut self) -> BrkieW<'_, DmaintenSpec> {
        BrkieW::new(self, 7)
    }
    #[doc = "Bit 8 - < update DMA request enable"]
    #[inline(always)]
    pub fn upden(&mut self) -> UpdenW<'_, DmaintenSpec> {
        UpdenW::new(self, 8)
    }
    #[doc = "Bit 9 - < channel 0 capture/compare DMA request enable"]
    #[inline(always)]
    pub fn ch0den(&mut self) -> Ch0denW<'_, DmaintenSpec> {
        Ch0denW::new(self, 9)
    }
    #[doc = "Bit 10 - < channel 1 capture/compare DMA request enable"]
    #[inline(always)]
    pub fn ch1den(&mut self) -> Ch1denW<'_, DmaintenSpec> {
        Ch1denW::new(self, 10)
    }
    #[doc = "Bit 11 - < channel 2 capture/compare DMA request enable"]
    #[inline(always)]
    pub fn ch2den(&mut self) -> Ch2denW<'_, DmaintenSpec> {
        Ch2denW::new(self, 11)
    }
    #[doc = "Bit 12 - < channel 3 capture/compare DMA request enable"]
    #[inline(always)]
    pub fn ch3den(&mut self) -> Ch3denW<'_, DmaintenSpec> {
        Ch3denW::new(self, 12)
    }
    #[doc = "Bit 13 - < commutation DMA request enable"]
    #[inline(always)]
    pub fn cmtden(&mut self) -> CmtdenW<'_, DmaintenSpec> {
        CmtdenW::new(self, 13)
    }
    #[doc = "Bit 14 - < trigger DMA request enable"]
    #[inline(always)]
    pub fn trgden(&mut self) -> TrgdenW<'_, DmaintenSpec> {
        TrgdenW::new(self, 14)
    }
}
#[doc = "< TIMER DMA and interrupt enable register\n\nYou can [`read`](crate::Reg::read) this register and get [`dmainten::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dmainten::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DmaintenSpec;
impl crate::RegisterSpec for DmaintenSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dmainten::R`](R) reader structure"]
impl crate::Readable for DmaintenSpec {}
#[doc = "`write(|w| ..)` method takes [`dmainten::W`](W) writer structure"]
impl crate::Writable for DmaintenSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets dmainten to value 0"]
impl crate::Resettable for DmaintenSpec {}
