#[doc = "Register `bc` reader"]
pub type R = crate::R<BcSpec>;
#[doc = "Register `bc` writer"]
pub type W = crate::W<BcSpec>;
#[doc = "Field `cr0` reader - < pin 0 clear bit"]
pub type Cr0R = crate::BitReader;
#[doc = "Field `cr0` writer - < pin 0 clear bit"]
pub type Cr0W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `cr1` reader - < pin 1 clear bit"]
pub type Cr1R = crate::BitReader;
#[doc = "Field `cr1` writer - < pin 1 clear bit"]
pub type Cr1W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `cr2` reader - < pin 2 clear bit"]
pub type Cr2R = crate::BitReader;
#[doc = "Field `cr2` writer - < pin 2 clear bit"]
pub type Cr2W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `cr3` reader - < pin 3 clear bit"]
pub type Cr3R = crate::BitReader;
#[doc = "Field `cr3` writer - < pin 3 clear bit"]
pub type Cr3W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `cr4` reader - < pin 4 clear bit"]
pub type Cr4R = crate::BitReader;
#[doc = "Field `cr4` writer - < pin 4 clear bit"]
pub type Cr4W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `cr5` reader - < pin 5 clear bit"]
pub type Cr5R = crate::BitReader;
#[doc = "Field `cr5` writer - < pin 5 clear bit"]
pub type Cr5W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `cr6` reader - < pin 6 clear bit"]
pub type Cr6R = crate::BitReader;
#[doc = "Field `cr6` writer - < pin 6 clear bit"]
pub type Cr6W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `cr7` reader - < pin 7 clear bit"]
pub type Cr7R = crate::BitReader;
#[doc = "Field `cr7` writer - < pin 7 clear bit"]
pub type Cr7W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `cr8` reader - < pin 8 clear bit"]
pub type Cr8R = crate::BitReader;
#[doc = "Field `cr8` writer - < pin 8 clear bit"]
pub type Cr8W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `cr9` reader - < pin 9 clear bit"]
pub type Cr9R = crate::BitReader;
#[doc = "Field `cr9` writer - < pin 9 clear bit"]
pub type Cr9W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `cr10` reader - < pin 10 clear bit"]
pub type Cr10R = crate::BitReader;
#[doc = "Field `cr10` writer - < pin 10 clear bit"]
pub type Cr10W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `cr11` reader - < pin 11 clear bit"]
pub type Cr11R = crate::BitReader;
#[doc = "Field `cr11` writer - < pin 11 clear bit"]
pub type Cr11W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `cr12` reader - < pin 12 clear bit"]
pub type Cr12R = crate::BitReader;
#[doc = "Field `cr12` writer - < pin 12 clear bit"]
pub type Cr12W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `cr13` reader - < pin 13 clear bit"]
pub type Cr13R = crate::BitReader;
#[doc = "Field `cr13` writer - < pin 13 clear bit"]
pub type Cr13W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `cr14` reader - < pin 14 clear bit"]
pub type Cr14R = crate::BitReader;
#[doc = "Field `cr14` writer - < pin 14 clear bit"]
pub type Cr14W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `cr15` reader - < pin 15 clear bit"]
pub type Cr15R = crate::BitReader;
#[doc = "Field `cr15` writer - < pin 15 clear bit"]
pub type Cr15W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - < pin 0 clear bit"]
    #[inline(always)]
    pub fn cr0(&self) -> Cr0R {
        Cr0R::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - < pin 1 clear bit"]
    #[inline(always)]
    pub fn cr1(&self) -> Cr1R {
        Cr1R::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - < pin 2 clear bit"]
    #[inline(always)]
    pub fn cr2(&self) -> Cr2R {
        Cr2R::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - < pin 3 clear bit"]
    #[inline(always)]
    pub fn cr3(&self) -> Cr3R {
        Cr3R::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - < pin 4 clear bit"]
    #[inline(always)]
    pub fn cr4(&self) -> Cr4R {
        Cr4R::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - < pin 5 clear bit"]
    #[inline(always)]
    pub fn cr5(&self) -> Cr5R {
        Cr5R::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - < pin 6 clear bit"]
    #[inline(always)]
    pub fn cr6(&self) -> Cr6R {
        Cr6R::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - < pin 7 clear bit"]
    #[inline(always)]
    pub fn cr7(&self) -> Cr7R {
        Cr7R::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - < pin 8 clear bit"]
    #[inline(always)]
    pub fn cr8(&self) -> Cr8R {
        Cr8R::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - < pin 9 clear bit"]
    #[inline(always)]
    pub fn cr9(&self) -> Cr9R {
        Cr9R::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - < pin 10 clear bit"]
    #[inline(always)]
    pub fn cr10(&self) -> Cr10R {
        Cr10R::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - < pin 11 clear bit"]
    #[inline(always)]
    pub fn cr11(&self) -> Cr11R {
        Cr11R::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - < pin 12 clear bit"]
    #[inline(always)]
    pub fn cr12(&self) -> Cr12R {
        Cr12R::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - < pin 13 clear bit"]
    #[inline(always)]
    pub fn cr13(&self) -> Cr13R {
        Cr13R::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - < pin 14 clear bit"]
    #[inline(always)]
    pub fn cr14(&self) -> Cr14R {
        Cr14R::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - < pin 15 clear bit"]
    #[inline(always)]
    pub fn cr15(&self) -> Cr15R {
        Cr15R::new(((self.bits >> 15) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - < pin 0 clear bit"]
    #[inline(always)]
    pub fn cr0(&mut self) -> Cr0W<'_, BcSpec> {
        Cr0W::new(self, 0)
    }
    #[doc = "Bit 1 - < pin 1 clear bit"]
    #[inline(always)]
    pub fn cr1(&mut self) -> Cr1W<'_, BcSpec> {
        Cr1W::new(self, 1)
    }
    #[doc = "Bit 2 - < pin 2 clear bit"]
    #[inline(always)]
    pub fn cr2(&mut self) -> Cr2W<'_, BcSpec> {
        Cr2W::new(self, 2)
    }
    #[doc = "Bit 3 - < pin 3 clear bit"]
    #[inline(always)]
    pub fn cr3(&mut self) -> Cr3W<'_, BcSpec> {
        Cr3W::new(self, 3)
    }
    #[doc = "Bit 4 - < pin 4 clear bit"]
    #[inline(always)]
    pub fn cr4(&mut self) -> Cr4W<'_, BcSpec> {
        Cr4W::new(self, 4)
    }
    #[doc = "Bit 5 - < pin 5 clear bit"]
    #[inline(always)]
    pub fn cr5(&mut self) -> Cr5W<'_, BcSpec> {
        Cr5W::new(self, 5)
    }
    #[doc = "Bit 6 - < pin 6 clear bit"]
    #[inline(always)]
    pub fn cr6(&mut self) -> Cr6W<'_, BcSpec> {
        Cr6W::new(self, 6)
    }
    #[doc = "Bit 7 - < pin 7 clear bit"]
    #[inline(always)]
    pub fn cr7(&mut self) -> Cr7W<'_, BcSpec> {
        Cr7W::new(self, 7)
    }
    #[doc = "Bit 8 - < pin 8 clear bit"]
    #[inline(always)]
    pub fn cr8(&mut self) -> Cr8W<'_, BcSpec> {
        Cr8W::new(self, 8)
    }
    #[doc = "Bit 9 - < pin 9 clear bit"]
    #[inline(always)]
    pub fn cr9(&mut self) -> Cr9W<'_, BcSpec> {
        Cr9W::new(self, 9)
    }
    #[doc = "Bit 10 - < pin 10 clear bit"]
    #[inline(always)]
    pub fn cr10(&mut self) -> Cr10W<'_, BcSpec> {
        Cr10W::new(self, 10)
    }
    #[doc = "Bit 11 - < pin 11 clear bit"]
    #[inline(always)]
    pub fn cr11(&mut self) -> Cr11W<'_, BcSpec> {
        Cr11W::new(self, 11)
    }
    #[doc = "Bit 12 - < pin 12 clear bit"]
    #[inline(always)]
    pub fn cr12(&mut self) -> Cr12W<'_, BcSpec> {
        Cr12W::new(self, 12)
    }
    #[doc = "Bit 13 - < pin 13 clear bit"]
    #[inline(always)]
    pub fn cr13(&mut self) -> Cr13W<'_, BcSpec> {
        Cr13W::new(self, 13)
    }
    #[doc = "Bit 14 - < pin 14 clear bit"]
    #[inline(always)]
    pub fn cr14(&mut self) -> Cr14W<'_, BcSpec> {
        Cr14W::new(self, 14)
    }
    #[doc = "Bit 15 - < pin 15 clear bit"]
    #[inline(always)]
    pub fn cr15(&mut self) -> Cr15W<'_, BcSpec> {
        Cr15W::new(self, 15)
    }
}
#[doc = "< GPIO bit clear register\n\nYou can [`read`](crate::Reg::read) this register and get [`bc::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bc::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct BcSpec;
impl crate::RegisterSpec for BcSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`bc::R`](R) reader structure"]
impl crate::Readable for BcSpec {}
#[doc = "`write(|w| ..)` method takes [`bc::W`](W) writer structure"]
impl crate::Writable for BcSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets bc to value 0"]
impl crate::Resettable for BcSpec {}
