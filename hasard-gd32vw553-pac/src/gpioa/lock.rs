#[doc = "Register `lock` reader"]
pub type R = crate::R<LockSpec>;
#[doc = "Register `lock` writer"]
pub type W = crate::W<LockSpec>;
#[doc = "Field `lk0` reader - < pin 0 lock bit"]
pub type Lk0R = crate::BitReader;
#[doc = "Field `lk0` writer - < pin 0 lock bit"]
pub type Lk0W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `lk1` reader - < pin 1 lock bit"]
pub type Lk1R = crate::BitReader;
#[doc = "Field `lk1` writer - < pin 1 lock bit"]
pub type Lk1W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `lk2` reader - < pin 2 lock bit"]
pub type Lk2R = crate::BitReader;
#[doc = "Field `lk2` writer - < pin 2 lock bit"]
pub type Lk2W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `lk3` reader - < pin 3 lock bit"]
pub type Lk3R = crate::BitReader;
#[doc = "Field `lk3` writer - < pin 3 lock bit"]
pub type Lk3W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `lk4` reader - < pin 4 lock bit"]
pub type Lk4R = crate::BitReader;
#[doc = "Field `lk4` writer - < pin 4 lock bit"]
pub type Lk4W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `lk5` reader - < pin 5 lock bit"]
pub type Lk5R = crate::BitReader;
#[doc = "Field `lk5` writer - < pin 5 lock bit"]
pub type Lk5W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `lk6` reader - < pin 6 lock bit"]
pub type Lk6R = crate::BitReader;
#[doc = "Field `lk6` writer - < pin 6 lock bit"]
pub type Lk6W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `lk7` reader - < pin 7 lock bit"]
pub type Lk7R = crate::BitReader;
#[doc = "Field `lk7` writer - < pin 7 lock bit"]
pub type Lk7W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `lk8` reader - < pin 8 lock bit"]
pub type Lk8R = crate::BitReader;
#[doc = "Field `lk8` writer - < pin 8 lock bit"]
pub type Lk8W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `lk9` reader - < pin 9 lock bit"]
pub type Lk9R = crate::BitReader;
#[doc = "Field `lk9` writer - < pin 9 lock bit"]
pub type Lk9W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `lk10` reader - < pin 10 lock bit"]
pub type Lk10R = crate::BitReader;
#[doc = "Field `lk10` writer - < pin 10 lock bit"]
pub type Lk10W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `lk11` reader - < pin 11 lock bit"]
pub type Lk11R = crate::BitReader;
#[doc = "Field `lk11` writer - < pin 11 lock bit"]
pub type Lk11W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `lk12` reader - < pin 12 lock bit"]
pub type Lk12R = crate::BitReader;
#[doc = "Field `lk12` writer - < pin 12 lock bit"]
pub type Lk12W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `lk13` reader - < pin 13 lock bit"]
pub type Lk13R = crate::BitReader;
#[doc = "Field `lk13` writer - < pin 13 lock bit"]
pub type Lk13W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `lk14` reader - < pin 14 lock bit"]
pub type Lk14R = crate::BitReader;
#[doc = "Field `lk14` writer - < pin 14 lock bit"]
pub type Lk14W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `lk15` reader - < pin 15 lock bit"]
pub type Lk15R = crate::BitReader;
#[doc = "Field `lk15` writer - < pin 15 lock bit"]
pub type Lk15W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `lkk` reader - < pin sequence lock key"]
pub type LkkR = crate::BitReader;
#[doc = "Field `lkk` writer - < pin sequence lock key"]
pub type LkkW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - < pin 0 lock bit"]
    #[inline(always)]
    pub fn lk0(&self) -> Lk0R {
        Lk0R::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - < pin 1 lock bit"]
    #[inline(always)]
    pub fn lk1(&self) -> Lk1R {
        Lk1R::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - < pin 2 lock bit"]
    #[inline(always)]
    pub fn lk2(&self) -> Lk2R {
        Lk2R::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - < pin 3 lock bit"]
    #[inline(always)]
    pub fn lk3(&self) -> Lk3R {
        Lk3R::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - < pin 4 lock bit"]
    #[inline(always)]
    pub fn lk4(&self) -> Lk4R {
        Lk4R::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - < pin 5 lock bit"]
    #[inline(always)]
    pub fn lk5(&self) -> Lk5R {
        Lk5R::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - < pin 6 lock bit"]
    #[inline(always)]
    pub fn lk6(&self) -> Lk6R {
        Lk6R::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - < pin 7 lock bit"]
    #[inline(always)]
    pub fn lk7(&self) -> Lk7R {
        Lk7R::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - < pin 8 lock bit"]
    #[inline(always)]
    pub fn lk8(&self) -> Lk8R {
        Lk8R::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - < pin 9 lock bit"]
    #[inline(always)]
    pub fn lk9(&self) -> Lk9R {
        Lk9R::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - < pin 10 lock bit"]
    #[inline(always)]
    pub fn lk10(&self) -> Lk10R {
        Lk10R::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - < pin 11 lock bit"]
    #[inline(always)]
    pub fn lk11(&self) -> Lk11R {
        Lk11R::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - < pin 12 lock bit"]
    #[inline(always)]
    pub fn lk12(&self) -> Lk12R {
        Lk12R::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - < pin 13 lock bit"]
    #[inline(always)]
    pub fn lk13(&self) -> Lk13R {
        Lk13R::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - < pin 14 lock bit"]
    #[inline(always)]
    pub fn lk14(&self) -> Lk14R {
        Lk14R::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - < pin 15 lock bit"]
    #[inline(always)]
    pub fn lk15(&self) -> Lk15R {
        Lk15R::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - < pin sequence lock key"]
    #[inline(always)]
    pub fn lkk(&self) -> LkkR {
        LkkR::new(((self.bits >> 16) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - < pin 0 lock bit"]
    #[inline(always)]
    pub fn lk0(&mut self) -> Lk0W<'_, LockSpec> {
        Lk0W::new(self, 0)
    }
    #[doc = "Bit 1 - < pin 1 lock bit"]
    #[inline(always)]
    pub fn lk1(&mut self) -> Lk1W<'_, LockSpec> {
        Lk1W::new(self, 1)
    }
    #[doc = "Bit 2 - < pin 2 lock bit"]
    #[inline(always)]
    pub fn lk2(&mut self) -> Lk2W<'_, LockSpec> {
        Lk2W::new(self, 2)
    }
    #[doc = "Bit 3 - < pin 3 lock bit"]
    #[inline(always)]
    pub fn lk3(&mut self) -> Lk3W<'_, LockSpec> {
        Lk3W::new(self, 3)
    }
    #[doc = "Bit 4 - < pin 4 lock bit"]
    #[inline(always)]
    pub fn lk4(&mut self) -> Lk4W<'_, LockSpec> {
        Lk4W::new(self, 4)
    }
    #[doc = "Bit 5 - < pin 5 lock bit"]
    #[inline(always)]
    pub fn lk5(&mut self) -> Lk5W<'_, LockSpec> {
        Lk5W::new(self, 5)
    }
    #[doc = "Bit 6 - < pin 6 lock bit"]
    #[inline(always)]
    pub fn lk6(&mut self) -> Lk6W<'_, LockSpec> {
        Lk6W::new(self, 6)
    }
    #[doc = "Bit 7 - < pin 7 lock bit"]
    #[inline(always)]
    pub fn lk7(&mut self) -> Lk7W<'_, LockSpec> {
        Lk7W::new(self, 7)
    }
    #[doc = "Bit 8 - < pin 8 lock bit"]
    #[inline(always)]
    pub fn lk8(&mut self) -> Lk8W<'_, LockSpec> {
        Lk8W::new(self, 8)
    }
    #[doc = "Bit 9 - < pin 9 lock bit"]
    #[inline(always)]
    pub fn lk9(&mut self) -> Lk9W<'_, LockSpec> {
        Lk9W::new(self, 9)
    }
    #[doc = "Bit 10 - < pin 10 lock bit"]
    #[inline(always)]
    pub fn lk10(&mut self) -> Lk10W<'_, LockSpec> {
        Lk10W::new(self, 10)
    }
    #[doc = "Bit 11 - < pin 11 lock bit"]
    #[inline(always)]
    pub fn lk11(&mut self) -> Lk11W<'_, LockSpec> {
        Lk11W::new(self, 11)
    }
    #[doc = "Bit 12 - < pin 12 lock bit"]
    #[inline(always)]
    pub fn lk12(&mut self) -> Lk12W<'_, LockSpec> {
        Lk12W::new(self, 12)
    }
    #[doc = "Bit 13 - < pin 13 lock bit"]
    #[inline(always)]
    pub fn lk13(&mut self) -> Lk13W<'_, LockSpec> {
        Lk13W::new(self, 13)
    }
    #[doc = "Bit 14 - < pin 14 lock bit"]
    #[inline(always)]
    pub fn lk14(&mut self) -> Lk14W<'_, LockSpec> {
        Lk14W::new(self, 14)
    }
    #[doc = "Bit 15 - < pin 15 lock bit"]
    #[inline(always)]
    pub fn lk15(&mut self) -> Lk15W<'_, LockSpec> {
        Lk15W::new(self, 15)
    }
    #[doc = "Bit 16 - < pin sequence lock key"]
    #[inline(always)]
    pub fn lkk(&mut self) -> LkkW<'_, LockSpec> {
        LkkW::new(self, 16)
    }
}
#[doc = "< GPIO port configuration lock register\n\nYou can [`read`](crate::Reg::read) this register and get [`lock::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`lock::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct LockSpec;
impl crate::RegisterSpec for LockSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`lock::R`](R) reader structure"]
impl crate::Readable for LockSpec {}
#[doc = "`write(|w| ..)` method takes [`lock::W`](W) writer structure"]
impl crate::Writable for LockSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets lock to value 0"]
impl crate::Resettable for LockSpec {}
