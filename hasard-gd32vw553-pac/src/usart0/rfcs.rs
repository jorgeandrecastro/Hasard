#[doc = "Register `rfcs` reader"]
pub type R = crate::R<RfcsSpec>;
#[doc = "Register `rfcs` writer"]
pub type W = crate::W<RfcsSpec>;
#[doc = "Field `elnack` reader - < early NACK"]
pub type ElnackR = crate::BitReader;
#[doc = "Field `elnack` writer - < early NACK"]
pub type ElnackW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `rfen` reader - < enable receive FIFO"]
pub type RfenR = crate::BitReader;
#[doc = "Field `rfen` writer - < enable receive FIFO"]
pub type RfenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `rffie` reader - < enable receive FIFO full interrupt"]
pub type RffieR = crate::BitReader;
#[doc = "Field `rffie` writer - < enable receive FIFO full interrupt"]
pub type RffieW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `rfe` reader - < receive FIFO empty flag"]
pub type RfeR = crate::BitReader;
#[doc = "Field `rfe` writer - < receive FIFO empty flag"]
pub type RfeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `rff` reader - < receive FIFO full flag"]
pub type RffR = crate::BitReader;
#[doc = "Field `rff` writer - < receive FIFO full flag"]
pub type RffW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `rfcnt` reader - < receive FIFO counter number"]
pub type RfcntR = crate::FieldReader;
#[doc = "Field `rfcnt` writer - < receive FIFO counter number"]
pub type RfcntW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `rffint` reader - < receive FIFO full interrupt flag"]
pub type RffintR = crate::BitReader;
#[doc = "Field `rffint` writer - < receive FIFO full interrupt flag"]
pub type RffintW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - < early NACK"]
    #[inline(always)]
    pub fn elnack(&self) -> ElnackR {
        ElnackR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 8 - < enable receive FIFO"]
    #[inline(always)]
    pub fn rfen(&self) -> RfenR {
        RfenR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - < enable receive FIFO full interrupt"]
    #[inline(always)]
    pub fn rffie(&self) -> RffieR {
        RffieR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - < receive FIFO empty flag"]
    #[inline(always)]
    pub fn rfe(&self) -> RfeR {
        RfeR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - < receive FIFO full flag"]
    #[inline(always)]
    pub fn rff(&self) -> RffR {
        RffR::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bits 12:14 - < receive FIFO counter number"]
    #[inline(always)]
    pub fn rfcnt(&self) -> RfcntR {
        RfcntR::new(((self.bits >> 12) & 7) as u8)
    }
    #[doc = "Bit 15 - < receive FIFO full interrupt flag"]
    #[inline(always)]
    pub fn rffint(&self) -> RffintR {
        RffintR::new(((self.bits >> 15) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - < early NACK"]
    #[inline(always)]
    pub fn elnack(&mut self) -> ElnackW<'_, RfcsSpec> {
        ElnackW::new(self, 0)
    }
    #[doc = "Bit 8 - < enable receive FIFO"]
    #[inline(always)]
    pub fn rfen(&mut self) -> RfenW<'_, RfcsSpec> {
        RfenW::new(self, 8)
    }
    #[doc = "Bit 9 - < enable receive FIFO full interrupt"]
    #[inline(always)]
    pub fn rffie(&mut self) -> RffieW<'_, RfcsSpec> {
        RffieW::new(self, 9)
    }
    #[doc = "Bit 10 - < receive FIFO empty flag"]
    #[inline(always)]
    pub fn rfe(&mut self) -> RfeW<'_, RfcsSpec> {
        RfeW::new(self, 10)
    }
    #[doc = "Bit 11 - < receive FIFO full flag"]
    #[inline(always)]
    pub fn rff(&mut self) -> RffW<'_, RfcsSpec> {
        RffW::new(self, 11)
    }
    #[doc = "Bits 12:14 - < receive FIFO counter number"]
    #[inline(always)]
    pub fn rfcnt(&mut self) -> RfcntW<'_, RfcsSpec> {
        RfcntW::new(self, 12)
    }
    #[doc = "Bit 15 - < receive FIFO full interrupt flag"]
    #[inline(always)]
    pub fn rffint(&mut self) -> RffintW<'_, RfcsSpec> {
        RffintW::new(self, 15)
    }
}
#[doc = "< USART receive FIFO control and status register\n\nYou can [`read`](crate::Reg::read) this register and get [`rfcs::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rfcs::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RfcsSpec;
impl crate::RegisterSpec for RfcsSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rfcs::R`](R) reader structure"]
impl crate::Readable for RfcsSpec {}
#[doc = "`write(|w| ..)` method takes [`rfcs::W`](W) writer structure"]
impl crate::Writable for RfcsSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets rfcs to value 0"]
impl crate::Resettable for RfcsSpec {}
