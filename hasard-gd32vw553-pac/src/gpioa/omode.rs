#[doc = "Register `omode` reader"]
pub type R = crate::R<OmodeSpec>;
#[doc = "Register `omode` writer"]
pub type W = crate::W<OmodeSpec>;
#[doc = "Field `om0` reader - < pin 0 output mode bit"]
pub type Om0R = crate::BitReader;
#[doc = "Field `om0` writer - < pin 0 output mode bit"]
pub type Om0W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `om1` reader - < pin 1 output mode bit"]
pub type Om1R = crate::BitReader;
#[doc = "Field `om1` writer - < pin 1 output mode bit"]
pub type Om1W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `om2` reader - < pin 2 output mode bit"]
pub type Om2R = crate::BitReader;
#[doc = "Field `om2` writer - < pin 2 output mode bit"]
pub type Om2W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `om3` reader - < pin 3 output mode bit"]
pub type Om3R = crate::BitReader;
#[doc = "Field `om3` writer - < pin 3 output mode bit"]
pub type Om3W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `om4` reader - < pin 4 output mode bit"]
pub type Om4R = crate::BitReader;
#[doc = "Field `om4` writer - < pin 4 output mode bit"]
pub type Om4W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `om5` reader - < pin 5 output mode bit"]
pub type Om5R = crate::BitReader;
#[doc = "Field `om5` writer - < pin 5 output mode bit"]
pub type Om5W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `om6` reader - < pin 6 output mode bit"]
pub type Om6R = crate::BitReader;
#[doc = "Field `om6` writer - < pin 6 output mode bit"]
pub type Om6W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `om7` reader - < pin 7 output mode bit"]
pub type Om7R = crate::BitReader;
#[doc = "Field `om7` writer - < pin 7 output mode bit"]
pub type Om7W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `om8` reader - < pin 8 output mode bit"]
pub type Om8R = crate::BitReader;
#[doc = "Field `om8` writer - < pin 8 output mode bit"]
pub type Om8W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `om9` reader - < pin 9 output mode bit"]
pub type Om9R = crate::BitReader;
#[doc = "Field `om9` writer - < pin 9 output mode bit"]
pub type Om9W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `om10` reader - < pin 10 output mode bit"]
pub type Om10R = crate::BitReader;
#[doc = "Field `om10` writer - < pin 10 output mode bit"]
pub type Om10W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `om11` reader - < pin 11 output mode bit"]
pub type Om11R = crate::BitReader;
#[doc = "Field `om11` writer - < pin 11 output mode bit"]
pub type Om11W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `om12` reader - < pin 12 output mode bit"]
pub type Om12R = crate::BitReader;
#[doc = "Field `om12` writer - < pin 12 output mode bit"]
pub type Om12W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `om13` reader - < pin 13 output mode bit"]
pub type Om13R = crate::BitReader;
#[doc = "Field `om13` writer - < pin 13 output mode bit"]
pub type Om13W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `om14` reader - < pin 14 output mode bit"]
pub type Om14R = crate::BitReader;
#[doc = "Field `om14` writer - < pin 14 output mode bit"]
pub type Om14W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `om15` reader - < pin 15 output mode bit"]
pub type Om15R = crate::BitReader;
#[doc = "Field `om15` writer - < pin 15 output mode bit"]
pub type Om15W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - < pin 0 output mode bit"]
    #[inline(always)]
    pub fn om0(&self) -> Om0R {
        Om0R::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - < pin 1 output mode bit"]
    #[inline(always)]
    pub fn om1(&self) -> Om1R {
        Om1R::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - < pin 2 output mode bit"]
    #[inline(always)]
    pub fn om2(&self) -> Om2R {
        Om2R::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - < pin 3 output mode bit"]
    #[inline(always)]
    pub fn om3(&self) -> Om3R {
        Om3R::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - < pin 4 output mode bit"]
    #[inline(always)]
    pub fn om4(&self) -> Om4R {
        Om4R::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - < pin 5 output mode bit"]
    #[inline(always)]
    pub fn om5(&self) -> Om5R {
        Om5R::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - < pin 6 output mode bit"]
    #[inline(always)]
    pub fn om6(&self) -> Om6R {
        Om6R::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - < pin 7 output mode bit"]
    #[inline(always)]
    pub fn om7(&self) -> Om7R {
        Om7R::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - < pin 8 output mode bit"]
    #[inline(always)]
    pub fn om8(&self) -> Om8R {
        Om8R::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - < pin 9 output mode bit"]
    #[inline(always)]
    pub fn om9(&self) -> Om9R {
        Om9R::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - < pin 10 output mode bit"]
    #[inline(always)]
    pub fn om10(&self) -> Om10R {
        Om10R::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - < pin 11 output mode bit"]
    #[inline(always)]
    pub fn om11(&self) -> Om11R {
        Om11R::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - < pin 12 output mode bit"]
    #[inline(always)]
    pub fn om12(&self) -> Om12R {
        Om12R::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - < pin 13 output mode bit"]
    #[inline(always)]
    pub fn om13(&self) -> Om13R {
        Om13R::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - < pin 14 output mode bit"]
    #[inline(always)]
    pub fn om14(&self) -> Om14R {
        Om14R::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - < pin 15 output mode bit"]
    #[inline(always)]
    pub fn om15(&self) -> Om15R {
        Om15R::new(((self.bits >> 15) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - < pin 0 output mode bit"]
    #[inline(always)]
    pub fn om0(&mut self) -> Om0W<'_, OmodeSpec> {
        Om0W::new(self, 0)
    }
    #[doc = "Bit 1 - < pin 1 output mode bit"]
    #[inline(always)]
    pub fn om1(&mut self) -> Om1W<'_, OmodeSpec> {
        Om1W::new(self, 1)
    }
    #[doc = "Bit 2 - < pin 2 output mode bit"]
    #[inline(always)]
    pub fn om2(&mut self) -> Om2W<'_, OmodeSpec> {
        Om2W::new(self, 2)
    }
    #[doc = "Bit 3 - < pin 3 output mode bit"]
    #[inline(always)]
    pub fn om3(&mut self) -> Om3W<'_, OmodeSpec> {
        Om3W::new(self, 3)
    }
    #[doc = "Bit 4 - < pin 4 output mode bit"]
    #[inline(always)]
    pub fn om4(&mut self) -> Om4W<'_, OmodeSpec> {
        Om4W::new(self, 4)
    }
    #[doc = "Bit 5 - < pin 5 output mode bit"]
    #[inline(always)]
    pub fn om5(&mut self) -> Om5W<'_, OmodeSpec> {
        Om5W::new(self, 5)
    }
    #[doc = "Bit 6 - < pin 6 output mode bit"]
    #[inline(always)]
    pub fn om6(&mut self) -> Om6W<'_, OmodeSpec> {
        Om6W::new(self, 6)
    }
    #[doc = "Bit 7 - < pin 7 output mode bit"]
    #[inline(always)]
    pub fn om7(&mut self) -> Om7W<'_, OmodeSpec> {
        Om7W::new(self, 7)
    }
    #[doc = "Bit 8 - < pin 8 output mode bit"]
    #[inline(always)]
    pub fn om8(&mut self) -> Om8W<'_, OmodeSpec> {
        Om8W::new(self, 8)
    }
    #[doc = "Bit 9 - < pin 9 output mode bit"]
    #[inline(always)]
    pub fn om9(&mut self) -> Om9W<'_, OmodeSpec> {
        Om9W::new(self, 9)
    }
    #[doc = "Bit 10 - < pin 10 output mode bit"]
    #[inline(always)]
    pub fn om10(&mut self) -> Om10W<'_, OmodeSpec> {
        Om10W::new(self, 10)
    }
    #[doc = "Bit 11 - < pin 11 output mode bit"]
    #[inline(always)]
    pub fn om11(&mut self) -> Om11W<'_, OmodeSpec> {
        Om11W::new(self, 11)
    }
    #[doc = "Bit 12 - < pin 12 output mode bit"]
    #[inline(always)]
    pub fn om12(&mut self) -> Om12W<'_, OmodeSpec> {
        Om12W::new(self, 12)
    }
    #[doc = "Bit 13 - < pin 13 output mode bit"]
    #[inline(always)]
    pub fn om13(&mut self) -> Om13W<'_, OmodeSpec> {
        Om13W::new(self, 13)
    }
    #[doc = "Bit 14 - < pin 14 output mode bit"]
    #[inline(always)]
    pub fn om14(&mut self) -> Om14W<'_, OmodeSpec> {
        Om14W::new(self, 14)
    }
    #[doc = "Bit 15 - < pin 15 output mode bit"]
    #[inline(always)]
    pub fn om15(&mut self) -> Om15W<'_, OmodeSpec> {
        Om15W::new(self, 15)
    }
}
#[doc = "< GPIO port output mode register\n\nYou can [`read`](crate::Reg::read) this register and get [`omode::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`omode::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct OmodeSpec;
impl crate::RegisterSpec for OmodeSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`omode::R`](R) reader structure"]
impl crate::Readable for OmodeSpec {}
#[doc = "`write(|w| ..)` method takes [`omode::W`](W) writer structure"]
impl crate::Writable for OmodeSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets omode to value 0"]
impl crate::Resettable for OmodeSpec {}
