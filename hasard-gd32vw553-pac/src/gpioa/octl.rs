#[doc = "Register `octl` reader"]
pub type R = crate::R<OctlSpec>;
#[doc = "Register `octl` writer"]
pub type W = crate::W<OctlSpec>;
#[doc = "Field `octl0` reader - < pin 0 output bit"]
pub type Octl0R = crate::BitReader;
#[doc = "Field `octl0` writer - < pin 0 output bit"]
pub type Octl0W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `octl1` reader - < pin 1 output bit"]
pub type Octl1R = crate::BitReader;
#[doc = "Field `octl1` writer - < pin 1 output bit"]
pub type Octl1W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `octl2` reader - < pin 2 output bit"]
pub type Octl2R = crate::BitReader;
#[doc = "Field `octl2` writer - < pin 2 output bit"]
pub type Octl2W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `octl3` reader - < pin 3 output bit"]
pub type Octl3R = crate::BitReader;
#[doc = "Field `octl3` writer - < pin 3 output bit"]
pub type Octl3W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `octl4` reader - < pin 4 output bit"]
pub type Octl4R = crate::BitReader;
#[doc = "Field `octl4` writer - < pin 4 output bit"]
pub type Octl4W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `octl5` reader - < pin 5 output bit"]
pub type Octl5R = crate::BitReader;
#[doc = "Field `octl5` writer - < pin 5 output bit"]
pub type Octl5W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `octl6` reader - < pin 6 output bit"]
pub type Octl6R = crate::BitReader;
#[doc = "Field `octl6` writer - < pin 6 output bit"]
pub type Octl6W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `octl7` reader - < pin 7 output bit"]
pub type Octl7R = crate::BitReader;
#[doc = "Field `octl7` writer - < pin 7 output bit"]
pub type Octl7W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `octl8` reader - < pin 8 output bit"]
pub type Octl8R = crate::BitReader;
#[doc = "Field `octl8` writer - < pin 8 output bit"]
pub type Octl8W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `octl9` reader - < pin 9 output bit"]
pub type Octl9R = crate::BitReader;
#[doc = "Field `octl9` writer - < pin 9 output bit"]
pub type Octl9W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `octl10` reader - < pin 10 output bit"]
pub type Octl10R = crate::BitReader;
#[doc = "Field `octl10` writer - < pin 10 output bit"]
pub type Octl10W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `octl11` reader - < pin 11 output bit"]
pub type Octl11R = crate::BitReader;
#[doc = "Field `octl11` writer - < pin 11 output bit"]
pub type Octl11W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `octl12` reader - < pin 13 output bit"]
pub type Octl12R = crate::BitReader;
#[doc = "Field `octl12` writer - < pin 13 output bit"]
pub type Octl12W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `octl14` reader - < pin 14 output bit"]
pub type Octl14R = crate::BitReader;
#[doc = "Field `octl14` writer - < pin 14 output bit"]
pub type Octl14W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `octl15` reader - < pin 15 output bit"]
pub type Octl15R = crate::BitReader;
#[doc = "Field `octl15` writer - < pin 15 output bit"]
pub type Octl15W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - < pin 0 output bit"]
    #[inline(always)]
    pub fn octl0(&self) -> Octl0R {
        Octl0R::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - < pin 1 output bit"]
    #[inline(always)]
    pub fn octl1(&self) -> Octl1R {
        Octl1R::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - < pin 2 output bit"]
    #[inline(always)]
    pub fn octl2(&self) -> Octl2R {
        Octl2R::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - < pin 3 output bit"]
    #[inline(always)]
    pub fn octl3(&self) -> Octl3R {
        Octl3R::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - < pin 4 output bit"]
    #[inline(always)]
    pub fn octl4(&self) -> Octl4R {
        Octl4R::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - < pin 5 output bit"]
    #[inline(always)]
    pub fn octl5(&self) -> Octl5R {
        Octl5R::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - < pin 6 output bit"]
    #[inline(always)]
    pub fn octl6(&self) -> Octl6R {
        Octl6R::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - < pin 7 output bit"]
    #[inline(always)]
    pub fn octl7(&self) -> Octl7R {
        Octl7R::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - < pin 8 output bit"]
    #[inline(always)]
    pub fn octl8(&self) -> Octl8R {
        Octl8R::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - < pin 9 output bit"]
    #[inline(always)]
    pub fn octl9(&self) -> Octl9R {
        Octl9R::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - < pin 10 output bit"]
    #[inline(always)]
    pub fn octl10(&self) -> Octl10R {
        Octl10R::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - < pin 11 output bit"]
    #[inline(always)]
    pub fn octl11(&self) -> Octl11R {
        Octl11R::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - < pin 13 output bit"]
    #[inline(always)]
    pub fn octl12(&self) -> Octl12R {
        Octl12R::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 14 - < pin 14 output bit"]
    #[inline(always)]
    pub fn octl14(&self) -> Octl14R {
        Octl14R::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - < pin 15 output bit"]
    #[inline(always)]
    pub fn octl15(&self) -> Octl15R {
        Octl15R::new(((self.bits >> 15) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - < pin 0 output bit"]
    #[inline(always)]
    pub fn octl0(&mut self) -> Octl0W<'_, OctlSpec> {
        Octl0W::new(self, 0)
    }
    #[doc = "Bit 1 - < pin 1 output bit"]
    #[inline(always)]
    pub fn octl1(&mut self) -> Octl1W<'_, OctlSpec> {
        Octl1W::new(self, 1)
    }
    #[doc = "Bit 2 - < pin 2 output bit"]
    #[inline(always)]
    pub fn octl2(&mut self) -> Octl2W<'_, OctlSpec> {
        Octl2W::new(self, 2)
    }
    #[doc = "Bit 3 - < pin 3 output bit"]
    #[inline(always)]
    pub fn octl3(&mut self) -> Octl3W<'_, OctlSpec> {
        Octl3W::new(self, 3)
    }
    #[doc = "Bit 4 - < pin 4 output bit"]
    #[inline(always)]
    pub fn octl4(&mut self) -> Octl4W<'_, OctlSpec> {
        Octl4W::new(self, 4)
    }
    #[doc = "Bit 5 - < pin 5 output bit"]
    #[inline(always)]
    pub fn octl5(&mut self) -> Octl5W<'_, OctlSpec> {
        Octl5W::new(self, 5)
    }
    #[doc = "Bit 6 - < pin 6 output bit"]
    #[inline(always)]
    pub fn octl6(&mut self) -> Octl6W<'_, OctlSpec> {
        Octl6W::new(self, 6)
    }
    #[doc = "Bit 7 - < pin 7 output bit"]
    #[inline(always)]
    pub fn octl7(&mut self) -> Octl7W<'_, OctlSpec> {
        Octl7W::new(self, 7)
    }
    #[doc = "Bit 8 - < pin 8 output bit"]
    #[inline(always)]
    pub fn octl8(&mut self) -> Octl8W<'_, OctlSpec> {
        Octl8W::new(self, 8)
    }
    #[doc = "Bit 9 - < pin 9 output bit"]
    #[inline(always)]
    pub fn octl9(&mut self) -> Octl9W<'_, OctlSpec> {
        Octl9W::new(self, 9)
    }
    #[doc = "Bit 10 - < pin 10 output bit"]
    #[inline(always)]
    pub fn octl10(&mut self) -> Octl10W<'_, OctlSpec> {
        Octl10W::new(self, 10)
    }
    #[doc = "Bit 11 - < pin 11 output bit"]
    #[inline(always)]
    pub fn octl11(&mut self) -> Octl11W<'_, OctlSpec> {
        Octl11W::new(self, 11)
    }
    #[doc = "Bit 12 - < pin 13 output bit"]
    #[inline(always)]
    pub fn octl12(&mut self) -> Octl12W<'_, OctlSpec> {
        Octl12W::new(self, 12)
    }
    #[doc = "Bit 14 - < pin 14 output bit"]
    #[inline(always)]
    pub fn octl14(&mut self) -> Octl14W<'_, OctlSpec> {
        Octl14W::new(self, 14)
    }
    #[doc = "Bit 15 - < pin 15 output bit"]
    #[inline(always)]
    pub fn octl15(&mut self) -> Octl15W<'_, OctlSpec> {
        Octl15W::new(self, 15)
    }
}
#[doc = "< GPIO port output control register\n\nYou can [`read`](crate::Reg::read) this register and get [`octl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`octl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct OctlSpec;
impl crate::RegisterSpec for OctlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`octl::R`](R) reader structure"]
impl crate::Readable for OctlSpec {}
#[doc = "`write(|w| ..)` method takes [`octl::W`](W) writer structure"]
impl crate::Writable for OctlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets octl to value 0"]
impl crate::Resettable for OctlSpec {}
