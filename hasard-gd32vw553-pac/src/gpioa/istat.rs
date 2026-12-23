#[doc = "Register `istat` reader"]
pub type R = crate::R<IstatSpec>;
#[doc = "Register `istat` writer"]
pub type W = crate::W<IstatSpec>;
#[doc = "Field `istat0` reader - < pin 0 input status"]
pub type Istat0R = crate::BitReader;
#[doc = "Field `istat0` writer - < pin 0 input status"]
pub type Istat0W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `istat1` reader - < pin 1 input status"]
pub type Istat1R = crate::BitReader;
#[doc = "Field `istat1` writer - < pin 1 input status"]
pub type Istat1W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `istat2` reader - < pin 2 input status"]
pub type Istat2R = crate::BitReader;
#[doc = "Field `istat2` writer - < pin 2 input status"]
pub type Istat2W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `istat3` reader - < pin 3 input status"]
pub type Istat3R = crate::BitReader;
#[doc = "Field `istat3` writer - < pin 3 input status"]
pub type Istat3W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `istat4` reader - < pin 4 input status"]
pub type Istat4R = crate::BitReader;
#[doc = "Field `istat4` writer - < pin 4 input status"]
pub type Istat4W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `istat5` reader - < pin 5 input status"]
pub type Istat5R = crate::BitReader;
#[doc = "Field `istat5` writer - < pin 5 input status"]
pub type Istat5W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `istat6` reader - < pin 6 input status"]
pub type Istat6R = crate::BitReader;
#[doc = "Field `istat6` writer - < pin 6 input status"]
pub type Istat6W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `istat7` reader - < pin 7 input status"]
pub type Istat7R = crate::BitReader;
#[doc = "Field `istat7` writer - < pin 7 input status"]
pub type Istat7W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `istat8` reader - < pin 8 input status"]
pub type Istat8R = crate::BitReader;
#[doc = "Field `istat8` writer - < pin 8 input status"]
pub type Istat8W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `istat9` reader - < pin 9 input status"]
pub type Istat9R = crate::BitReader;
#[doc = "Field `istat9` writer - < pin 9 input status"]
pub type Istat9W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `istat10` reader - < pin 10 input status"]
pub type Istat10R = crate::BitReader;
#[doc = "Field `istat10` writer - < pin 10 input status"]
pub type Istat10W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `istat11` reader - < pin 11 input status"]
pub type Istat11R = crate::BitReader;
#[doc = "Field `istat11` writer - < pin 11 input status"]
pub type Istat11W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `istat12` reader - < pin 12 input status"]
pub type Istat12R = crate::BitReader;
#[doc = "Field `istat12` writer - < pin 12 input status"]
pub type Istat12W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `istat13` reader - < pin 13 input status"]
pub type Istat13R = crate::BitReader;
#[doc = "Field `istat13` writer - < pin 13 input status"]
pub type Istat13W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `istat14` reader - < pin 14 input status"]
pub type Istat14R = crate::BitReader;
#[doc = "Field `istat14` writer - < pin 14 input status"]
pub type Istat14W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `istat15` reader - < pin 15 input status"]
pub type Istat15R = crate::BitReader;
#[doc = "Field `istat15` writer - < pin 15 input status"]
pub type Istat15W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - < pin 0 input status"]
    #[inline(always)]
    pub fn istat0(&self) -> Istat0R {
        Istat0R::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - < pin 1 input status"]
    #[inline(always)]
    pub fn istat1(&self) -> Istat1R {
        Istat1R::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - < pin 2 input status"]
    #[inline(always)]
    pub fn istat2(&self) -> Istat2R {
        Istat2R::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - < pin 3 input status"]
    #[inline(always)]
    pub fn istat3(&self) -> Istat3R {
        Istat3R::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - < pin 4 input status"]
    #[inline(always)]
    pub fn istat4(&self) -> Istat4R {
        Istat4R::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - < pin 5 input status"]
    #[inline(always)]
    pub fn istat5(&self) -> Istat5R {
        Istat5R::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - < pin 6 input status"]
    #[inline(always)]
    pub fn istat6(&self) -> Istat6R {
        Istat6R::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - < pin 7 input status"]
    #[inline(always)]
    pub fn istat7(&self) -> Istat7R {
        Istat7R::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - < pin 8 input status"]
    #[inline(always)]
    pub fn istat8(&self) -> Istat8R {
        Istat8R::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - < pin 9 input status"]
    #[inline(always)]
    pub fn istat9(&self) -> Istat9R {
        Istat9R::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - < pin 10 input status"]
    #[inline(always)]
    pub fn istat10(&self) -> Istat10R {
        Istat10R::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - < pin 11 input status"]
    #[inline(always)]
    pub fn istat11(&self) -> Istat11R {
        Istat11R::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - < pin 12 input status"]
    #[inline(always)]
    pub fn istat12(&self) -> Istat12R {
        Istat12R::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - < pin 13 input status"]
    #[inline(always)]
    pub fn istat13(&self) -> Istat13R {
        Istat13R::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - < pin 14 input status"]
    #[inline(always)]
    pub fn istat14(&self) -> Istat14R {
        Istat14R::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - < pin 15 input status"]
    #[inline(always)]
    pub fn istat15(&self) -> Istat15R {
        Istat15R::new(((self.bits >> 15) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - < pin 0 input status"]
    #[inline(always)]
    pub fn istat0(&mut self) -> Istat0W<'_, IstatSpec> {
        Istat0W::new(self, 0)
    }
    #[doc = "Bit 1 - < pin 1 input status"]
    #[inline(always)]
    pub fn istat1(&mut self) -> Istat1W<'_, IstatSpec> {
        Istat1W::new(self, 1)
    }
    #[doc = "Bit 2 - < pin 2 input status"]
    #[inline(always)]
    pub fn istat2(&mut self) -> Istat2W<'_, IstatSpec> {
        Istat2W::new(self, 2)
    }
    #[doc = "Bit 3 - < pin 3 input status"]
    #[inline(always)]
    pub fn istat3(&mut self) -> Istat3W<'_, IstatSpec> {
        Istat3W::new(self, 3)
    }
    #[doc = "Bit 4 - < pin 4 input status"]
    #[inline(always)]
    pub fn istat4(&mut self) -> Istat4W<'_, IstatSpec> {
        Istat4W::new(self, 4)
    }
    #[doc = "Bit 5 - < pin 5 input status"]
    #[inline(always)]
    pub fn istat5(&mut self) -> Istat5W<'_, IstatSpec> {
        Istat5W::new(self, 5)
    }
    #[doc = "Bit 6 - < pin 6 input status"]
    #[inline(always)]
    pub fn istat6(&mut self) -> Istat6W<'_, IstatSpec> {
        Istat6W::new(self, 6)
    }
    #[doc = "Bit 7 - < pin 7 input status"]
    #[inline(always)]
    pub fn istat7(&mut self) -> Istat7W<'_, IstatSpec> {
        Istat7W::new(self, 7)
    }
    #[doc = "Bit 8 - < pin 8 input status"]
    #[inline(always)]
    pub fn istat8(&mut self) -> Istat8W<'_, IstatSpec> {
        Istat8W::new(self, 8)
    }
    #[doc = "Bit 9 - < pin 9 input status"]
    #[inline(always)]
    pub fn istat9(&mut self) -> Istat9W<'_, IstatSpec> {
        Istat9W::new(self, 9)
    }
    #[doc = "Bit 10 - < pin 10 input status"]
    #[inline(always)]
    pub fn istat10(&mut self) -> Istat10W<'_, IstatSpec> {
        Istat10W::new(self, 10)
    }
    #[doc = "Bit 11 - < pin 11 input status"]
    #[inline(always)]
    pub fn istat11(&mut self) -> Istat11W<'_, IstatSpec> {
        Istat11W::new(self, 11)
    }
    #[doc = "Bit 12 - < pin 12 input status"]
    #[inline(always)]
    pub fn istat12(&mut self) -> Istat12W<'_, IstatSpec> {
        Istat12W::new(self, 12)
    }
    #[doc = "Bit 13 - < pin 13 input status"]
    #[inline(always)]
    pub fn istat13(&mut self) -> Istat13W<'_, IstatSpec> {
        Istat13W::new(self, 13)
    }
    #[doc = "Bit 14 - < pin 14 input status"]
    #[inline(always)]
    pub fn istat14(&mut self) -> Istat14W<'_, IstatSpec> {
        Istat14W::new(self, 14)
    }
    #[doc = "Bit 15 - < pin 15 input status"]
    #[inline(always)]
    pub fn istat15(&mut self) -> Istat15W<'_, IstatSpec> {
        Istat15W::new(self, 15)
    }
}
#[doc = "< GPIO port input status register\n\nYou can [`read`](crate::Reg::read) this register and get [`istat::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`istat::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IstatSpec;
impl crate::RegisterSpec for IstatSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`istat::R`](R) reader structure"]
impl crate::Readable for IstatSpec {}
#[doc = "`write(|w| ..)` method takes [`istat::W`](W) writer structure"]
impl crate::Writable for IstatSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets istat to value 0"]
impl crate::Resettable for IstatSpec {}
