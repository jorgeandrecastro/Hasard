#[doc = "Register `ctl1` reader"]
pub type R = crate::R<Ctl1Spec>;
#[doc = "Register `ctl1` writer"]
pub type W = crate::W<Ctl1Spec>;
#[doc = "Field `dmaren` reader - < receive buffer dma enable"]
pub type DmarenR = crate::BitReader;
#[doc = "Field `dmaren` writer - < receive buffer dma enable"]
pub type DmarenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `dmaten` reader - < transmit buffer dma enable"]
pub type DmatenR = crate::BitReader;
#[doc = "Field `dmaten` writer - < transmit buffer dma enable"]
pub type DmatenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `nssdrv` reader - < drive NSS output"]
pub type NssdrvR = crate::BitReader;
#[doc = "Field `nssdrv` writer - < drive NSS output"]
pub type NssdrvW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tmod` reader - < SPI TI mode enable"]
pub type TmodR = crate::BitReader;
#[doc = "Field `tmod` writer - < SPI TI mode enable"]
pub type TmodW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `errie` reader - < errors interrupt enable"]
pub type ErrieR = crate::BitReader;
#[doc = "Field `errie` writer - < errors interrupt enable"]
pub type ErrieW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `rbneie` reader - < receive buffer not empty interrupt enable"]
pub type RbneieR = crate::BitReader;
#[doc = "Field `rbneie` writer - < receive buffer not empty interrupt enable"]
pub type RbneieW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tbeie` reader - < transmit buffer empty interrupt enable"]
pub type TbeieR = crate::BitReader;
#[doc = "Field `tbeie` writer - < transmit buffer empty interrupt enable"]
pub type TbeieW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - < receive buffer dma enable"]
    #[inline(always)]
    pub fn dmaren(&self) -> DmarenR {
        DmarenR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - < transmit buffer dma enable"]
    #[inline(always)]
    pub fn dmaten(&self) -> DmatenR {
        DmatenR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - < drive NSS output"]
    #[inline(always)]
    pub fn nssdrv(&self) -> NssdrvR {
        NssdrvR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 4 - < SPI TI mode enable"]
    #[inline(always)]
    pub fn tmod(&self) -> TmodR {
        TmodR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - < errors interrupt enable"]
    #[inline(always)]
    pub fn errie(&self) -> ErrieR {
        ErrieR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - < receive buffer not empty interrupt enable"]
    #[inline(always)]
    pub fn rbneie(&self) -> RbneieR {
        RbneieR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - < transmit buffer empty interrupt enable"]
    #[inline(always)]
    pub fn tbeie(&self) -> TbeieR {
        TbeieR::new(((self.bits >> 7) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - < receive buffer dma enable"]
    #[inline(always)]
    pub fn dmaren(&mut self) -> DmarenW<'_, Ctl1Spec> {
        DmarenW::new(self, 0)
    }
    #[doc = "Bit 1 - < transmit buffer dma enable"]
    #[inline(always)]
    pub fn dmaten(&mut self) -> DmatenW<'_, Ctl1Spec> {
        DmatenW::new(self, 1)
    }
    #[doc = "Bit 2 - < drive NSS output"]
    #[inline(always)]
    pub fn nssdrv(&mut self) -> NssdrvW<'_, Ctl1Spec> {
        NssdrvW::new(self, 2)
    }
    #[doc = "Bit 4 - < SPI TI mode enable"]
    #[inline(always)]
    pub fn tmod(&mut self) -> TmodW<'_, Ctl1Spec> {
        TmodW::new(self, 4)
    }
    #[doc = "Bit 5 - < errors interrupt enable"]
    #[inline(always)]
    pub fn errie(&mut self) -> ErrieW<'_, Ctl1Spec> {
        ErrieW::new(self, 5)
    }
    #[doc = "Bit 6 - < receive buffer not empty interrupt enable"]
    #[inline(always)]
    pub fn rbneie(&mut self) -> RbneieW<'_, Ctl1Spec> {
        RbneieW::new(self, 6)
    }
    #[doc = "Bit 7 - < transmit buffer empty interrupt enable"]
    #[inline(always)]
    pub fn tbeie(&mut self) -> TbeieW<'_, Ctl1Spec> {
        TbeieW::new(self, 7)
    }
}
#[doc = "< SPI control register 1\n\nYou can [`read`](crate::Reg::read) this register and get [`ctl1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctl1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ctl1Spec;
impl crate::RegisterSpec for Ctl1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ctl1::R`](R) reader structure"]
impl crate::Readable for Ctl1Spec {}
#[doc = "`write(|w| ..)` method takes [`ctl1::W`](W) writer structure"]
impl crate::Writable for Ctl1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ctl1 to value 0"]
impl crate::Resettable for Ctl1Spec {}
