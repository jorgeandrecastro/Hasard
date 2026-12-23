#[doc = "Register `intf1` reader"]
pub type R = crate::R<Intf1Spec>;
#[doc = "Register `intf1` writer"]
pub type W = crate::W<Intf1Spec>;
#[doc = "Field `feeif` reader - < FIFO error and exception flag"]
pub type FeeifR = crate::BitReader;
#[doc = "Field `feeif` writer - < FIFO error and exception flag"]
pub type FeeifW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `sdeif` reader - < single data mode exception flag"]
pub type SdeifR = crate::BitReader;
#[doc = "Field `sdeif` writer - < single data mode exception flag"]
pub type SdeifW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `taeif` reader - < transfer access error flag"]
pub type TaeifR = crate::BitReader;
#[doc = "Field `taeif` writer - < transfer access error flag"]
pub type TaeifW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `htfif` reader - < half transfer finish flag"]
pub type HtfifR = crate::BitReader;
#[doc = "Field `htfif` writer - < half transfer finish flag"]
pub type HtfifW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ftfif` reader - < full transfer finish flag"]
pub type FtfifR = crate::BitReader;
#[doc = "Field `ftfif` writer - < full transfer finish flag"]
pub type FtfifW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - < FIFO error and exception flag"]
    #[inline(always)]
    pub fn feeif(&self) -> FeeifR {
        FeeifR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 2 - < single data mode exception flag"]
    #[inline(always)]
    pub fn sdeif(&self) -> SdeifR {
        SdeifR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - < transfer access error flag"]
    #[inline(always)]
    pub fn taeif(&self) -> TaeifR {
        TaeifR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - < half transfer finish flag"]
    #[inline(always)]
    pub fn htfif(&self) -> HtfifR {
        HtfifR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - < full transfer finish flag"]
    #[inline(always)]
    pub fn ftfif(&self) -> FtfifR {
        FtfifR::new(((self.bits >> 5) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - < FIFO error and exception flag"]
    #[inline(always)]
    pub fn feeif(&mut self) -> FeeifW<'_, Intf1Spec> {
        FeeifW::new(self, 0)
    }
    #[doc = "Bit 2 - < single data mode exception flag"]
    #[inline(always)]
    pub fn sdeif(&mut self) -> SdeifW<'_, Intf1Spec> {
        SdeifW::new(self, 2)
    }
    #[doc = "Bit 3 - < transfer access error flag"]
    #[inline(always)]
    pub fn taeif(&mut self) -> TaeifW<'_, Intf1Spec> {
        TaeifW::new(self, 3)
    }
    #[doc = "Bit 4 - < half transfer finish flag"]
    #[inline(always)]
    pub fn htfif(&mut self) -> HtfifW<'_, Intf1Spec> {
        HtfifW::new(self, 4)
    }
    #[doc = "Bit 5 - < full transfer finish flag"]
    #[inline(always)]
    pub fn ftfif(&mut self) -> FtfifW<'_, Intf1Spec> {
        FtfifW::new(self, 5)
    }
}
#[doc = "< DMA interrupt flag register 1\n\nYou can [`read`](crate::Reg::read) this register and get [`intf1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`intf1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Intf1Spec;
impl crate::RegisterSpec for Intf1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`intf1::R`](R) reader structure"]
impl crate::Readable for Intf1Spec {}
#[doc = "`write(|w| ..)` method takes [`intf1::W`](W) writer structure"]
impl crate::Writable for Intf1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets intf1 to value 0"]
impl crate::Resettable for Intf1Spec {}
