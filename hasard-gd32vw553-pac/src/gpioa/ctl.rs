#[doc = "Register `ctl` reader"]
pub type R = crate::R<CtlSpec>;
#[doc = "Register `ctl` writer"]
pub type W = crate::W<CtlSpec>;
#[doc = "Field `ctl0` reader - < pin 0 configuration bits"]
pub type Ctl0R = crate::FieldReader;
#[doc = "Field `ctl0` writer - < pin 0 configuration bits"]
pub type Ctl0W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `ctl1` reader - < pin 1 configuration bits"]
pub type Ctl1R = crate::FieldReader;
#[doc = "Field `ctl1` writer - < pin 1 configuration bits"]
pub type Ctl1W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `ctl2` reader - < pin 2 configuration bits"]
pub type Ctl2R = crate::FieldReader;
#[doc = "Field `ctl2` writer - < pin 2 configuration bits"]
pub type Ctl2W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `ctl3` reader - < pin 3 configuration bits"]
pub type Ctl3R = crate::FieldReader;
#[doc = "Field `ctl3` writer - < pin 3 configuration bits"]
pub type Ctl3W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `ctl4` reader - < pin 4 configuration bits"]
pub type Ctl4R = crate::FieldReader;
#[doc = "Field `ctl4` writer - < pin 4 configuration bits"]
pub type Ctl4W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `ctl5` reader - < pin 5 configuration bits"]
pub type Ctl5R = crate::FieldReader;
#[doc = "Field `ctl5` writer - < pin 5 configuration bits"]
pub type Ctl5W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `ctl6` reader - < pin 6 configuration bits"]
pub type Ctl6R = crate::FieldReader;
#[doc = "Field `ctl6` writer - < pin 6 configuration bits"]
pub type Ctl6W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `ctl7` reader - < pin 7 configuration bits"]
pub type Ctl7R = crate::FieldReader;
#[doc = "Field `ctl7` writer - < pin 7 configuration bits"]
pub type Ctl7W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `ctl8` reader - < pin 8 configuration bits"]
pub type Ctl8R = crate::FieldReader;
#[doc = "Field `ctl8` writer - < pin 8 configuration bits"]
pub type Ctl8W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `ctl9` reader - < pin 9 configuration bits"]
pub type Ctl9R = crate::FieldReader;
#[doc = "Field `ctl9` writer - < pin 9 configuration bits"]
pub type Ctl9W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `ctl10` reader - < pin 10 configuration bits"]
pub type Ctl10R = crate::FieldReader;
#[doc = "Field `ctl10` writer - < pin 10 configuration bits"]
pub type Ctl10W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `ctl11` reader - < pin 11 configuration bits"]
pub type Ctl11R = crate::FieldReader;
#[doc = "Field `ctl11` writer - < pin 11 configuration bits"]
pub type Ctl11W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `ctl12` reader - < pin 12 configuration bits"]
pub type Ctl12R = crate::FieldReader;
#[doc = "Field `ctl12` writer - < pin 12 configuration bits"]
pub type Ctl12W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `ctl13` reader - < pin 13 configuration bits"]
pub type Ctl13R = crate::FieldReader;
#[doc = "Field `ctl13` writer - < pin 13 configuration bits"]
pub type Ctl13W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `ctl14` reader - < pin 14 configuration bits"]
pub type Ctl14R = crate::FieldReader;
#[doc = "Field `ctl14` writer - < pin 14 configuration bits"]
pub type Ctl14W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `ctl15` reader - < pin 15 configuration bits"]
pub type Ctl15R = crate::FieldReader;
#[doc = "Field `ctl15` writer - < pin 15 configuration bits"]
pub type Ctl15W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bits 0:1 - < pin 0 configuration bits"]
    #[inline(always)]
    pub fn ctl0(&self) -> Ctl0R {
        Ctl0R::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 2:3 - < pin 1 configuration bits"]
    #[inline(always)]
    pub fn ctl1(&self) -> Ctl1R {
        Ctl1R::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bits 4:5 - < pin 2 configuration bits"]
    #[inline(always)]
    pub fn ctl2(&self) -> Ctl2R {
        Ctl2R::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bits 6:7 - < pin 3 configuration bits"]
    #[inline(always)]
    pub fn ctl3(&self) -> Ctl3R {
        Ctl3R::new(((self.bits >> 6) & 3) as u8)
    }
    #[doc = "Bits 8:9 - < pin 4 configuration bits"]
    #[inline(always)]
    pub fn ctl4(&self) -> Ctl4R {
        Ctl4R::new(((self.bits >> 8) & 3) as u8)
    }
    #[doc = "Bits 10:11 - < pin 5 configuration bits"]
    #[inline(always)]
    pub fn ctl5(&self) -> Ctl5R {
        Ctl5R::new(((self.bits >> 10) & 3) as u8)
    }
    #[doc = "Bits 12:13 - < pin 6 configuration bits"]
    #[inline(always)]
    pub fn ctl6(&self) -> Ctl6R {
        Ctl6R::new(((self.bits >> 12) & 3) as u8)
    }
    #[doc = "Bits 14:15 - < pin 7 configuration bits"]
    #[inline(always)]
    pub fn ctl7(&self) -> Ctl7R {
        Ctl7R::new(((self.bits >> 14) & 3) as u8)
    }
    #[doc = "Bits 16:17 - < pin 8 configuration bits"]
    #[inline(always)]
    pub fn ctl8(&self) -> Ctl8R {
        Ctl8R::new(((self.bits >> 16) & 3) as u8)
    }
    #[doc = "Bits 18:19 - < pin 9 configuration bits"]
    #[inline(always)]
    pub fn ctl9(&self) -> Ctl9R {
        Ctl9R::new(((self.bits >> 18) & 3) as u8)
    }
    #[doc = "Bits 20:21 - < pin 10 configuration bits"]
    #[inline(always)]
    pub fn ctl10(&self) -> Ctl10R {
        Ctl10R::new(((self.bits >> 20) & 3) as u8)
    }
    #[doc = "Bits 22:23 - < pin 11 configuration bits"]
    #[inline(always)]
    pub fn ctl11(&self) -> Ctl11R {
        Ctl11R::new(((self.bits >> 22) & 3) as u8)
    }
    #[doc = "Bits 24:25 - < pin 12 configuration bits"]
    #[inline(always)]
    pub fn ctl12(&self) -> Ctl12R {
        Ctl12R::new(((self.bits >> 24) & 3) as u8)
    }
    #[doc = "Bits 26:27 - < pin 13 configuration bits"]
    #[inline(always)]
    pub fn ctl13(&self) -> Ctl13R {
        Ctl13R::new(((self.bits >> 26) & 3) as u8)
    }
    #[doc = "Bits 28:29 - < pin 14 configuration bits"]
    #[inline(always)]
    pub fn ctl14(&self) -> Ctl14R {
        Ctl14R::new(((self.bits >> 28) & 3) as u8)
    }
    #[doc = "Bits 30:31 - < pin 15 configuration bits"]
    #[inline(always)]
    pub fn ctl15(&self) -> Ctl15R {
        Ctl15R::new(((self.bits >> 30) & 3) as u8)
    }
}
impl W {
    #[doc = "Bits 0:1 - < pin 0 configuration bits"]
    #[inline(always)]
    pub fn ctl0(&mut self) -> Ctl0W<'_, CtlSpec> {
        Ctl0W::new(self, 0)
    }
    #[doc = "Bits 2:3 - < pin 1 configuration bits"]
    #[inline(always)]
    pub fn ctl1(&mut self) -> Ctl1W<'_, CtlSpec> {
        Ctl1W::new(self, 2)
    }
    #[doc = "Bits 4:5 - < pin 2 configuration bits"]
    #[inline(always)]
    pub fn ctl2(&mut self) -> Ctl2W<'_, CtlSpec> {
        Ctl2W::new(self, 4)
    }
    #[doc = "Bits 6:7 - < pin 3 configuration bits"]
    #[inline(always)]
    pub fn ctl3(&mut self) -> Ctl3W<'_, CtlSpec> {
        Ctl3W::new(self, 6)
    }
    #[doc = "Bits 8:9 - < pin 4 configuration bits"]
    #[inline(always)]
    pub fn ctl4(&mut self) -> Ctl4W<'_, CtlSpec> {
        Ctl4W::new(self, 8)
    }
    #[doc = "Bits 10:11 - < pin 5 configuration bits"]
    #[inline(always)]
    pub fn ctl5(&mut self) -> Ctl5W<'_, CtlSpec> {
        Ctl5W::new(self, 10)
    }
    #[doc = "Bits 12:13 - < pin 6 configuration bits"]
    #[inline(always)]
    pub fn ctl6(&mut self) -> Ctl6W<'_, CtlSpec> {
        Ctl6W::new(self, 12)
    }
    #[doc = "Bits 14:15 - < pin 7 configuration bits"]
    #[inline(always)]
    pub fn ctl7(&mut self) -> Ctl7W<'_, CtlSpec> {
        Ctl7W::new(self, 14)
    }
    #[doc = "Bits 16:17 - < pin 8 configuration bits"]
    #[inline(always)]
    pub fn ctl8(&mut self) -> Ctl8W<'_, CtlSpec> {
        Ctl8W::new(self, 16)
    }
    #[doc = "Bits 18:19 - < pin 9 configuration bits"]
    #[inline(always)]
    pub fn ctl9(&mut self) -> Ctl9W<'_, CtlSpec> {
        Ctl9W::new(self, 18)
    }
    #[doc = "Bits 20:21 - < pin 10 configuration bits"]
    #[inline(always)]
    pub fn ctl10(&mut self) -> Ctl10W<'_, CtlSpec> {
        Ctl10W::new(self, 20)
    }
    #[doc = "Bits 22:23 - < pin 11 configuration bits"]
    #[inline(always)]
    pub fn ctl11(&mut self) -> Ctl11W<'_, CtlSpec> {
        Ctl11W::new(self, 22)
    }
    #[doc = "Bits 24:25 - < pin 12 configuration bits"]
    #[inline(always)]
    pub fn ctl12(&mut self) -> Ctl12W<'_, CtlSpec> {
        Ctl12W::new(self, 24)
    }
    #[doc = "Bits 26:27 - < pin 13 configuration bits"]
    #[inline(always)]
    pub fn ctl13(&mut self) -> Ctl13W<'_, CtlSpec> {
        Ctl13W::new(self, 26)
    }
    #[doc = "Bits 28:29 - < pin 14 configuration bits"]
    #[inline(always)]
    pub fn ctl14(&mut self) -> Ctl14W<'_, CtlSpec> {
        Ctl14W::new(self, 28)
    }
    #[doc = "Bits 30:31 - < pin 15 configuration bits"]
    #[inline(always)]
    pub fn ctl15(&mut self) -> Ctl15W<'_, CtlSpec> {
        Ctl15W::new(self, 30)
    }
}
#[doc = "< GPIO port control register\n\nYou can [`read`](crate::Reg::read) this register and get [`ctl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CtlSpec;
impl crate::RegisterSpec for CtlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ctl::R`](R) reader structure"]
impl crate::Readable for CtlSpec {}
#[doc = "`write(|w| ..)` method takes [`ctl::W`](W) writer structure"]
impl crate::Writable for CtlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ctl to value 0"]
impl crate::Resettable for CtlSpec {}
