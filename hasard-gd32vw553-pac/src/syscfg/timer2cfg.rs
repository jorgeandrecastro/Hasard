#[doc = "Register `timer2cfg` reader"]
pub type R = crate::R<Timer2cfgSpec>;
#[doc = "Register `timer2cfg` writer"]
pub type W = crate::W<Timer2cfgSpec>;
#[doc = "Field `tscfg0` reader - < Quadrature decoder mode 0"]
pub type Tscfg0R = crate::FieldReader;
#[doc = "Field `tscfg0` writer - < Quadrature decoder mode 0"]
pub type Tscfg0W<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `tscfg1` reader - < Quadrature decoder mode 1"]
pub type Tscfg1R = crate::FieldReader;
#[doc = "Field `tscfg1` writer - < Quadrature decoder mode 1"]
pub type Tscfg1W<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `tscfg2` reader - < Quadrature decoder mode 2"]
pub type Tscfg2R = crate::FieldReader;
#[doc = "Field `tscfg2` writer - < Quadrature decoder mode 2"]
pub type Tscfg2W<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `tscfg3` reader - < restart model"]
pub type Tscfg3R = crate::FieldReader;
#[doc = "Field `tscfg3` writer - < restart model"]
pub type Tscfg3W<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `tscfg4` reader - < pause model"]
pub type Tscfg4R = crate::FieldReader;
#[doc = "Field `tscfg4` writer - < pause model"]
pub type Tscfg4W<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `tscfg5` reader - < event model"]
pub type Tscfg5R = crate::FieldReader;
#[doc = "Field `tscfg5` writer - < event model"]
pub type Tscfg5W<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `tscfg6` reader - < external clock model"]
pub type Tscfg6R = crate::FieldReader;
#[doc = "Field `tscfg6` writer - < external clock model"]
pub type Tscfg6W<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `tscfg7` reader - < slave mode disable"]
pub type Tscfg7R = crate::FieldReader;
#[doc = "Field `tscfg7` writer - < slave mode disable"]
pub type Tscfg7W<'a, REG> = crate::FieldWriter<'a, REG, 4>;
impl R {
    #[doc = "Bits 0:3 - < Quadrature decoder mode 0"]
    #[inline(always)]
    pub fn tscfg0(&self) -> Tscfg0R {
        Tscfg0R::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:7 - < Quadrature decoder mode 1"]
    #[inline(always)]
    pub fn tscfg1(&self) -> Tscfg1R {
        Tscfg1R::new(((self.bits >> 4) & 0x0f) as u8)
    }
    #[doc = "Bits 8:11 - < Quadrature decoder mode 2"]
    #[inline(always)]
    pub fn tscfg2(&self) -> Tscfg2R {
        Tscfg2R::new(((self.bits >> 8) & 0x0f) as u8)
    }
    #[doc = "Bits 12:15 - < restart model"]
    #[inline(always)]
    pub fn tscfg3(&self) -> Tscfg3R {
        Tscfg3R::new(((self.bits >> 12) & 0x0f) as u8)
    }
    #[doc = "Bits 16:19 - < pause model"]
    #[inline(always)]
    pub fn tscfg4(&self) -> Tscfg4R {
        Tscfg4R::new(((self.bits >> 16) & 0x0f) as u8)
    }
    #[doc = "Bits 20:23 - < event model"]
    #[inline(always)]
    pub fn tscfg5(&self) -> Tscfg5R {
        Tscfg5R::new(((self.bits >> 20) & 0x0f) as u8)
    }
    #[doc = "Bits 24:27 - < external clock model"]
    #[inline(always)]
    pub fn tscfg6(&self) -> Tscfg6R {
        Tscfg6R::new(((self.bits >> 24) & 0x0f) as u8)
    }
    #[doc = "Bits 28:31 - < slave mode disable"]
    #[inline(always)]
    pub fn tscfg7(&self) -> Tscfg7R {
        Tscfg7R::new(((self.bits >> 28) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:3 - < Quadrature decoder mode 0"]
    #[inline(always)]
    pub fn tscfg0(&mut self) -> Tscfg0W<'_, Timer2cfgSpec> {
        Tscfg0W::new(self, 0)
    }
    #[doc = "Bits 4:7 - < Quadrature decoder mode 1"]
    #[inline(always)]
    pub fn tscfg1(&mut self) -> Tscfg1W<'_, Timer2cfgSpec> {
        Tscfg1W::new(self, 4)
    }
    #[doc = "Bits 8:11 - < Quadrature decoder mode 2"]
    #[inline(always)]
    pub fn tscfg2(&mut self) -> Tscfg2W<'_, Timer2cfgSpec> {
        Tscfg2W::new(self, 8)
    }
    #[doc = "Bits 12:15 - < restart model"]
    #[inline(always)]
    pub fn tscfg3(&mut self) -> Tscfg3W<'_, Timer2cfgSpec> {
        Tscfg3W::new(self, 12)
    }
    #[doc = "Bits 16:19 - < pause model"]
    #[inline(always)]
    pub fn tscfg4(&mut self) -> Tscfg4W<'_, Timer2cfgSpec> {
        Tscfg4W::new(self, 16)
    }
    #[doc = "Bits 20:23 - < event model"]
    #[inline(always)]
    pub fn tscfg5(&mut self) -> Tscfg5W<'_, Timer2cfgSpec> {
        Tscfg5W::new(self, 20)
    }
    #[doc = "Bits 24:27 - < external clock model"]
    #[inline(always)]
    pub fn tscfg6(&mut self) -> Tscfg6W<'_, Timer2cfgSpec> {
        Tscfg6W::new(self, 24)
    }
    #[doc = "Bits 28:31 - < slave mode disable"]
    #[inline(always)]
    pub fn tscfg7(&mut self) -> Tscfg7W<'_, Timer2cfgSpec> {
        Tscfg7W::new(self, 28)
    }
}
#[doc = "< Timer2 controls the register from slave model\n\nYou can [`read`](crate::Reg::read) this register and get [`timer2cfg::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer2cfg::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Timer2cfgSpec;
impl crate::RegisterSpec for Timer2cfgSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`timer2cfg::R`](R) reader structure"]
impl crate::Readable for Timer2cfgSpec {}
#[doc = "`write(|w| ..)` method takes [`timer2cfg::W`](W) writer structure"]
impl crate::Writable for Timer2cfgSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets timer2cfg to value 0"]
impl crate::Resettable for Timer2cfgSpec {}
