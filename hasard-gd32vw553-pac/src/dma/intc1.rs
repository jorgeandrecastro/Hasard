#[doc = "Register `intc1` reader"]
pub type R = crate::R<Intc1Spec>;
#[doc = "Register `intc1` writer"]
pub type W = crate::W<Intc1Spec>;
#[doc = "Field `feeifc` reader - < clear FIFO error and exception flag"]
pub type FeeifcR = crate::BitReader;
#[doc = "Field `feeifc` writer - < clear FIFO error and exception flag"]
pub type FeeifcW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `sdeifc` reader - < clear single data mode exception flag"]
pub type SdeifcR = crate::BitReader;
#[doc = "Field `sdeifc` writer - < clear single data mode exception flag"]
pub type SdeifcW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `taeifc` reader - < clear single data mode exception flag"]
pub type TaeifcR = crate::BitReader;
#[doc = "Field `taeifc` writer - < clear single data mode exception flag"]
pub type TaeifcW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `htfifc` reader - < clear half transfer finish flag"]
pub type HtfifcR = crate::BitReader;
#[doc = "Field `htfifc` writer - < clear half transfer finish flag"]
pub type HtfifcW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ftfifc` reader - < clear full transfer finish flag"]
pub type FtfifcR = crate::BitReader;
#[doc = "Field `ftfifc` writer - < clear full transfer finish flag"]
pub type FtfifcW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - < clear FIFO error and exception flag"]
    #[inline(always)]
    pub fn feeifc(&self) -> FeeifcR {
        FeeifcR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 2 - < clear single data mode exception flag"]
    #[inline(always)]
    pub fn sdeifc(&self) -> SdeifcR {
        SdeifcR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - < clear single data mode exception flag"]
    #[inline(always)]
    pub fn taeifc(&self) -> TaeifcR {
        TaeifcR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - < clear half transfer finish flag"]
    #[inline(always)]
    pub fn htfifc(&self) -> HtfifcR {
        HtfifcR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - < clear full transfer finish flag"]
    #[inline(always)]
    pub fn ftfifc(&self) -> FtfifcR {
        FtfifcR::new(((self.bits >> 5) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - < clear FIFO error and exception flag"]
    #[inline(always)]
    pub fn feeifc(&mut self) -> FeeifcW<'_, Intc1Spec> {
        FeeifcW::new(self, 0)
    }
    #[doc = "Bit 2 - < clear single data mode exception flag"]
    #[inline(always)]
    pub fn sdeifc(&mut self) -> SdeifcW<'_, Intc1Spec> {
        SdeifcW::new(self, 2)
    }
    #[doc = "Bit 3 - < clear single data mode exception flag"]
    #[inline(always)]
    pub fn taeifc(&mut self) -> TaeifcW<'_, Intc1Spec> {
        TaeifcW::new(self, 3)
    }
    #[doc = "Bit 4 - < clear half transfer finish flag"]
    #[inline(always)]
    pub fn htfifc(&mut self) -> HtfifcW<'_, Intc1Spec> {
        HtfifcW::new(self, 4)
    }
    #[doc = "Bit 5 - < clear full transfer finish flag"]
    #[inline(always)]
    pub fn ftfifc(&mut self) -> FtfifcW<'_, Intc1Spec> {
        FtfifcW::new(self, 5)
    }
}
#[doc = "< DMA interrupt flag clear register 1\n\nYou can [`read`](crate::Reg::read) this register and get [`intc1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`intc1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Intc1Spec;
impl crate::RegisterSpec for Intc1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`intc1::R`](R) reader structure"]
impl crate::Readable for Intc1Spec {}
#[doc = "`write(|w| ..)` method takes [`intc1::W`](W) writer structure"]
impl crate::Writable for Intc1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets intc1 to value 0"]
impl crate::Resettable for Intc1Spec {}
