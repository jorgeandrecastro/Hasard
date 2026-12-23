#[doc = "Register `ospd` reader"]
pub type R = crate::R<OspdSpec>;
#[doc = "Register `ospd` writer"]
pub type W = crate::W<OspdSpec>;
#[doc = "Field `ospd0` reader - < pin 0 output max speed bits"]
pub type Ospd0R = crate::FieldReader;
#[doc = "Field `ospd0` writer - < pin 0 output max speed bits"]
pub type Ospd0W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `ospd1` reader - < pin 1 output max speed bits"]
pub type Ospd1R = crate::FieldReader;
#[doc = "Field `ospd1` writer - < pin 1 output max speed bits"]
pub type Ospd1W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `ospd2` reader - < pin 2 output max speed bits"]
pub type Ospd2R = crate::FieldReader;
#[doc = "Field `ospd2` writer - < pin 2 output max speed bits"]
pub type Ospd2W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `ospd3` reader - < pin 3 output max speed bits"]
pub type Ospd3R = crate::FieldReader;
#[doc = "Field `ospd3` writer - < pin 3 output max speed bits"]
pub type Ospd3W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `ospd4` reader - < pin 4 output max speed bits"]
pub type Ospd4R = crate::FieldReader;
#[doc = "Field `ospd4` writer - < pin 4 output max speed bits"]
pub type Ospd4W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `ospd5` reader - < pin 5 output max speed bits"]
pub type Ospd5R = crate::FieldReader;
#[doc = "Field `ospd5` writer - < pin 5 output max speed bits"]
pub type Ospd5W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `ospd6` reader - < pin 6 output max speed bits"]
pub type Ospd6R = crate::FieldReader;
#[doc = "Field `ospd6` writer - < pin 6 output max speed bits"]
pub type Ospd6W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `ospd7` reader - < pin 7 output max speed bits"]
pub type Ospd7R = crate::FieldReader;
#[doc = "Field `ospd7` writer - < pin 7 output max speed bits"]
pub type Ospd7W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `ospd8` reader - < pin 8 output max speed bits"]
pub type Ospd8R = crate::FieldReader;
#[doc = "Field `ospd8` writer - < pin 8 output max speed bits"]
pub type Ospd8W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `ospd9` reader - < pin 9 output max speed bits"]
pub type Ospd9R = crate::FieldReader;
#[doc = "Field `ospd9` writer - < pin 9 output max speed bits"]
pub type Ospd9W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `ospd10` reader - < pin 10 output max speed bits"]
pub type Ospd10R = crate::FieldReader;
#[doc = "Field `ospd10` writer - < pin 10 output max speed bits"]
pub type Ospd10W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `ospd11` reader - < pin 11 output max speed bits"]
pub type Ospd11R = crate::FieldReader;
#[doc = "Field `ospd11` writer - < pin 11 output max speed bits"]
pub type Ospd11W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `ospd12` reader - < pin 12 output max speed bits"]
pub type Ospd12R = crate::FieldReader;
#[doc = "Field `ospd12` writer - < pin 12 output max speed bits"]
pub type Ospd12W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `ospd13` reader - < pin 13 output max speed bits"]
pub type Ospd13R = crate::FieldReader;
#[doc = "Field `ospd13` writer - < pin 13 output max speed bits"]
pub type Ospd13W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `ospd14` reader - < pin 14 output max speed bits"]
pub type Ospd14R = crate::FieldReader;
#[doc = "Field `ospd14` writer - < pin 14 output max speed bits"]
pub type Ospd14W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `ospd15` reader - < pin 15 output max speed bits"]
pub type Ospd15R = crate::FieldReader;
#[doc = "Field `ospd15` writer - < pin 15 output max speed bits"]
pub type Ospd15W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bits 0:1 - < pin 0 output max speed bits"]
    #[inline(always)]
    pub fn ospd0(&self) -> Ospd0R {
        Ospd0R::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 2:3 - < pin 1 output max speed bits"]
    #[inline(always)]
    pub fn ospd1(&self) -> Ospd1R {
        Ospd1R::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bits 4:5 - < pin 2 output max speed bits"]
    #[inline(always)]
    pub fn ospd2(&self) -> Ospd2R {
        Ospd2R::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bits 6:7 - < pin 3 output max speed bits"]
    #[inline(always)]
    pub fn ospd3(&self) -> Ospd3R {
        Ospd3R::new(((self.bits >> 6) & 3) as u8)
    }
    #[doc = "Bits 8:9 - < pin 4 output max speed bits"]
    #[inline(always)]
    pub fn ospd4(&self) -> Ospd4R {
        Ospd4R::new(((self.bits >> 8) & 3) as u8)
    }
    #[doc = "Bits 10:11 - < pin 5 output max speed bits"]
    #[inline(always)]
    pub fn ospd5(&self) -> Ospd5R {
        Ospd5R::new(((self.bits >> 10) & 3) as u8)
    }
    #[doc = "Bits 12:13 - < pin 6 output max speed bits"]
    #[inline(always)]
    pub fn ospd6(&self) -> Ospd6R {
        Ospd6R::new(((self.bits >> 12) & 3) as u8)
    }
    #[doc = "Bits 14:15 - < pin 7 output max speed bits"]
    #[inline(always)]
    pub fn ospd7(&self) -> Ospd7R {
        Ospd7R::new(((self.bits >> 14) & 3) as u8)
    }
    #[doc = "Bits 16:17 - < pin 8 output max speed bits"]
    #[inline(always)]
    pub fn ospd8(&self) -> Ospd8R {
        Ospd8R::new(((self.bits >> 16) & 3) as u8)
    }
    #[doc = "Bits 18:19 - < pin 9 output max speed bits"]
    #[inline(always)]
    pub fn ospd9(&self) -> Ospd9R {
        Ospd9R::new(((self.bits >> 18) & 3) as u8)
    }
    #[doc = "Bits 20:21 - < pin 10 output max speed bits"]
    #[inline(always)]
    pub fn ospd10(&self) -> Ospd10R {
        Ospd10R::new(((self.bits >> 20) & 3) as u8)
    }
    #[doc = "Bits 22:23 - < pin 11 output max speed bits"]
    #[inline(always)]
    pub fn ospd11(&self) -> Ospd11R {
        Ospd11R::new(((self.bits >> 22) & 3) as u8)
    }
    #[doc = "Bits 24:25 - < pin 12 output max speed bits"]
    #[inline(always)]
    pub fn ospd12(&self) -> Ospd12R {
        Ospd12R::new(((self.bits >> 24) & 3) as u8)
    }
    #[doc = "Bits 26:27 - < pin 13 output max speed bits"]
    #[inline(always)]
    pub fn ospd13(&self) -> Ospd13R {
        Ospd13R::new(((self.bits >> 26) & 3) as u8)
    }
    #[doc = "Bits 28:29 - < pin 14 output max speed bits"]
    #[inline(always)]
    pub fn ospd14(&self) -> Ospd14R {
        Ospd14R::new(((self.bits >> 28) & 3) as u8)
    }
    #[doc = "Bits 30:31 - < pin 15 output max speed bits"]
    #[inline(always)]
    pub fn ospd15(&self) -> Ospd15R {
        Ospd15R::new(((self.bits >> 30) & 3) as u8)
    }
}
impl W {
    #[doc = "Bits 0:1 - < pin 0 output max speed bits"]
    #[inline(always)]
    pub fn ospd0(&mut self) -> Ospd0W<'_, OspdSpec> {
        Ospd0W::new(self, 0)
    }
    #[doc = "Bits 2:3 - < pin 1 output max speed bits"]
    #[inline(always)]
    pub fn ospd1(&mut self) -> Ospd1W<'_, OspdSpec> {
        Ospd1W::new(self, 2)
    }
    #[doc = "Bits 4:5 - < pin 2 output max speed bits"]
    #[inline(always)]
    pub fn ospd2(&mut self) -> Ospd2W<'_, OspdSpec> {
        Ospd2W::new(self, 4)
    }
    #[doc = "Bits 6:7 - < pin 3 output max speed bits"]
    #[inline(always)]
    pub fn ospd3(&mut self) -> Ospd3W<'_, OspdSpec> {
        Ospd3W::new(self, 6)
    }
    #[doc = "Bits 8:9 - < pin 4 output max speed bits"]
    #[inline(always)]
    pub fn ospd4(&mut self) -> Ospd4W<'_, OspdSpec> {
        Ospd4W::new(self, 8)
    }
    #[doc = "Bits 10:11 - < pin 5 output max speed bits"]
    #[inline(always)]
    pub fn ospd5(&mut self) -> Ospd5W<'_, OspdSpec> {
        Ospd5W::new(self, 10)
    }
    #[doc = "Bits 12:13 - < pin 6 output max speed bits"]
    #[inline(always)]
    pub fn ospd6(&mut self) -> Ospd6W<'_, OspdSpec> {
        Ospd6W::new(self, 12)
    }
    #[doc = "Bits 14:15 - < pin 7 output max speed bits"]
    #[inline(always)]
    pub fn ospd7(&mut self) -> Ospd7W<'_, OspdSpec> {
        Ospd7W::new(self, 14)
    }
    #[doc = "Bits 16:17 - < pin 8 output max speed bits"]
    #[inline(always)]
    pub fn ospd8(&mut self) -> Ospd8W<'_, OspdSpec> {
        Ospd8W::new(self, 16)
    }
    #[doc = "Bits 18:19 - < pin 9 output max speed bits"]
    #[inline(always)]
    pub fn ospd9(&mut self) -> Ospd9W<'_, OspdSpec> {
        Ospd9W::new(self, 18)
    }
    #[doc = "Bits 20:21 - < pin 10 output max speed bits"]
    #[inline(always)]
    pub fn ospd10(&mut self) -> Ospd10W<'_, OspdSpec> {
        Ospd10W::new(self, 20)
    }
    #[doc = "Bits 22:23 - < pin 11 output max speed bits"]
    #[inline(always)]
    pub fn ospd11(&mut self) -> Ospd11W<'_, OspdSpec> {
        Ospd11W::new(self, 22)
    }
    #[doc = "Bits 24:25 - < pin 12 output max speed bits"]
    #[inline(always)]
    pub fn ospd12(&mut self) -> Ospd12W<'_, OspdSpec> {
        Ospd12W::new(self, 24)
    }
    #[doc = "Bits 26:27 - < pin 13 output max speed bits"]
    #[inline(always)]
    pub fn ospd13(&mut self) -> Ospd13W<'_, OspdSpec> {
        Ospd13W::new(self, 26)
    }
    #[doc = "Bits 28:29 - < pin 14 output max speed bits"]
    #[inline(always)]
    pub fn ospd14(&mut self) -> Ospd14W<'_, OspdSpec> {
        Ospd14W::new(self, 28)
    }
    #[doc = "Bits 30:31 - < pin 15 output max speed bits"]
    #[inline(always)]
    pub fn ospd15(&mut self) -> Ospd15W<'_, OspdSpec> {
        Ospd15W::new(self, 30)
    }
}
#[doc = "< GPIO port output speed register\n\nYou can [`read`](crate::Reg::read) this register and get [`ospd::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ospd::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct OspdSpec;
impl crate::RegisterSpec for OspdSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ospd::R`](R) reader structure"]
impl crate::Readable for OspdSpec {}
#[doc = "`write(|w| ..)` method takes [`ospd::W`](W) writer structure"]
impl crate::Writable for OspdSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ospd to value 0"]
impl crate::Resettable for OspdSpec {}
