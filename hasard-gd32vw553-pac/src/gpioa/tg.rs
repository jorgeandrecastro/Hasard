#[doc = "Register `tg` reader"]
pub type R = crate::R<TgSpec>;
#[doc = "Register `tg` writer"]
pub type W = crate::W<TgSpec>;
#[doc = "Field `tg0` reader - < pin 0 toggle bit"]
pub type Tg0R = crate::BitReader;
#[doc = "Field `tg0` writer - < pin 0 toggle bit"]
pub type Tg0W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tg1` reader - < pin 1 toggle bit"]
pub type Tg1R = crate::BitReader;
#[doc = "Field `tg1` writer - < pin 1 toggle bit"]
pub type Tg1W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tg2` reader - < pin 2 toggle bit"]
pub type Tg2R = crate::BitReader;
#[doc = "Field `tg2` writer - < pin 2 toggle bit"]
pub type Tg2W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tg3` reader - < pin 3 toggle bit"]
pub type Tg3R = crate::BitReader;
#[doc = "Field `tg3` writer - < pin 3 toggle bit"]
pub type Tg3W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tg4` reader - < pin 4 toggle bit"]
pub type Tg4R = crate::BitReader;
#[doc = "Field `tg4` writer - < pin 4 toggle bit"]
pub type Tg4W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tg5` reader - < pin 5 toggle bit"]
pub type Tg5R = crate::BitReader;
#[doc = "Field `tg5` writer - < pin 5 toggle bit"]
pub type Tg5W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tg6` reader - < pin 6 toggle bit"]
pub type Tg6R = crate::BitReader;
#[doc = "Field `tg6` writer - < pin 6 toggle bit"]
pub type Tg6W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tg7` reader - < pin 7 toggle bit"]
pub type Tg7R = crate::BitReader;
#[doc = "Field `tg7` writer - < pin 7 toggle bit"]
pub type Tg7W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tg8` reader - < pin 8 toggle bit"]
pub type Tg8R = crate::BitReader;
#[doc = "Field `tg8` writer - < pin 8 toggle bit"]
pub type Tg8W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tg9` reader - < pin 9 toggle bit"]
pub type Tg9R = crate::BitReader;
#[doc = "Field `tg9` writer - < pin 9 toggle bit"]
pub type Tg9W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tg10` reader - < pin 10 toggle bit"]
pub type Tg10R = crate::BitReader;
#[doc = "Field `tg10` writer - < pin 10 toggle bit"]
pub type Tg10W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tg11` reader - < pin 11 toggle bit"]
pub type Tg11R = crate::BitReader;
#[doc = "Field `tg11` writer - < pin 11 toggle bit"]
pub type Tg11W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tg12` reader - < pin 12 toggle bit"]
pub type Tg12R = crate::BitReader;
#[doc = "Field `tg12` writer - < pin 12 toggle bit"]
pub type Tg12W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tg13` reader - < pin 13 toggle bit"]
pub type Tg13R = crate::BitReader;
#[doc = "Field `tg13` writer - < pin 13 toggle bit"]
pub type Tg13W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tg14` reader - < pin 14 toggle bit"]
pub type Tg14R = crate::BitReader;
#[doc = "Field `tg14` writer - < pin 14 toggle bit"]
pub type Tg14W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tg15` reader - < pin 15 toggle bit"]
pub type Tg15R = crate::BitReader;
#[doc = "Field `tg15` writer - < pin 15 toggle bit"]
pub type Tg15W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - < pin 0 toggle bit"]
    #[inline(always)]
    pub fn tg0(&self) -> Tg0R {
        Tg0R::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - < pin 1 toggle bit"]
    #[inline(always)]
    pub fn tg1(&self) -> Tg1R {
        Tg1R::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - < pin 2 toggle bit"]
    #[inline(always)]
    pub fn tg2(&self) -> Tg2R {
        Tg2R::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - < pin 3 toggle bit"]
    #[inline(always)]
    pub fn tg3(&self) -> Tg3R {
        Tg3R::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - < pin 4 toggle bit"]
    #[inline(always)]
    pub fn tg4(&self) -> Tg4R {
        Tg4R::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - < pin 5 toggle bit"]
    #[inline(always)]
    pub fn tg5(&self) -> Tg5R {
        Tg5R::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - < pin 6 toggle bit"]
    #[inline(always)]
    pub fn tg6(&self) -> Tg6R {
        Tg6R::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - < pin 7 toggle bit"]
    #[inline(always)]
    pub fn tg7(&self) -> Tg7R {
        Tg7R::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - < pin 8 toggle bit"]
    #[inline(always)]
    pub fn tg8(&self) -> Tg8R {
        Tg8R::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - < pin 9 toggle bit"]
    #[inline(always)]
    pub fn tg9(&self) -> Tg9R {
        Tg9R::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - < pin 10 toggle bit"]
    #[inline(always)]
    pub fn tg10(&self) -> Tg10R {
        Tg10R::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - < pin 11 toggle bit"]
    #[inline(always)]
    pub fn tg11(&self) -> Tg11R {
        Tg11R::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - < pin 12 toggle bit"]
    #[inline(always)]
    pub fn tg12(&self) -> Tg12R {
        Tg12R::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - < pin 13 toggle bit"]
    #[inline(always)]
    pub fn tg13(&self) -> Tg13R {
        Tg13R::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - < pin 14 toggle bit"]
    #[inline(always)]
    pub fn tg14(&self) -> Tg14R {
        Tg14R::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - < pin 15 toggle bit"]
    #[inline(always)]
    pub fn tg15(&self) -> Tg15R {
        Tg15R::new(((self.bits >> 15) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - < pin 0 toggle bit"]
    #[inline(always)]
    pub fn tg0(&mut self) -> Tg0W<'_, TgSpec> {
        Tg0W::new(self, 0)
    }
    #[doc = "Bit 1 - < pin 1 toggle bit"]
    #[inline(always)]
    pub fn tg1(&mut self) -> Tg1W<'_, TgSpec> {
        Tg1W::new(self, 1)
    }
    #[doc = "Bit 2 - < pin 2 toggle bit"]
    #[inline(always)]
    pub fn tg2(&mut self) -> Tg2W<'_, TgSpec> {
        Tg2W::new(self, 2)
    }
    #[doc = "Bit 3 - < pin 3 toggle bit"]
    #[inline(always)]
    pub fn tg3(&mut self) -> Tg3W<'_, TgSpec> {
        Tg3W::new(self, 3)
    }
    #[doc = "Bit 4 - < pin 4 toggle bit"]
    #[inline(always)]
    pub fn tg4(&mut self) -> Tg4W<'_, TgSpec> {
        Tg4W::new(self, 4)
    }
    #[doc = "Bit 5 - < pin 5 toggle bit"]
    #[inline(always)]
    pub fn tg5(&mut self) -> Tg5W<'_, TgSpec> {
        Tg5W::new(self, 5)
    }
    #[doc = "Bit 6 - < pin 6 toggle bit"]
    #[inline(always)]
    pub fn tg6(&mut self) -> Tg6W<'_, TgSpec> {
        Tg6W::new(self, 6)
    }
    #[doc = "Bit 7 - < pin 7 toggle bit"]
    #[inline(always)]
    pub fn tg7(&mut self) -> Tg7W<'_, TgSpec> {
        Tg7W::new(self, 7)
    }
    #[doc = "Bit 8 - < pin 8 toggle bit"]
    #[inline(always)]
    pub fn tg8(&mut self) -> Tg8W<'_, TgSpec> {
        Tg8W::new(self, 8)
    }
    #[doc = "Bit 9 - < pin 9 toggle bit"]
    #[inline(always)]
    pub fn tg9(&mut self) -> Tg9W<'_, TgSpec> {
        Tg9W::new(self, 9)
    }
    #[doc = "Bit 10 - < pin 10 toggle bit"]
    #[inline(always)]
    pub fn tg10(&mut self) -> Tg10W<'_, TgSpec> {
        Tg10W::new(self, 10)
    }
    #[doc = "Bit 11 - < pin 11 toggle bit"]
    #[inline(always)]
    pub fn tg11(&mut self) -> Tg11W<'_, TgSpec> {
        Tg11W::new(self, 11)
    }
    #[doc = "Bit 12 - < pin 12 toggle bit"]
    #[inline(always)]
    pub fn tg12(&mut self) -> Tg12W<'_, TgSpec> {
        Tg12W::new(self, 12)
    }
    #[doc = "Bit 13 - < pin 13 toggle bit"]
    #[inline(always)]
    pub fn tg13(&mut self) -> Tg13W<'_, TgSpec> {
        Tg13W::new(self, 13)
    }
    #[doc = "Bit 14 - < pin 14 toggle bit"]
    #[inline(always)]
    pub fn tg14(&mut self) -> Tg14W<'_, TgSpec> {
        Tg14W::new(self, 14)
    }
    #[doc = "Bit 15 - < pin 15 toggle bit"]
    #[inline(always)]
    pub fn tg15(&mut self) -> Tg15W<'_, TgSpec> {
        Tg15W::new(self, 15)
    }
}
#[doc = "< GPIO port bit toggle register\n\nYou can [`read`](crate::Reg::read) this register and get [`tg::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tg::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TgSpec;
impl crate::RegisterSpec for TgSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`tg::R`](R) reader structure"]
impl crate::Readable for TgSpec {}
#[doc = "`write(|w| ..)` method takes [`tg::W`](W) writer structure"]
impl crate::Writable for TgSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets tg to value 0"]
impl crate::Resettable for TgSpec {}
