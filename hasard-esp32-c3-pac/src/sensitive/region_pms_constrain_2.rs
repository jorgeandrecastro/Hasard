#[doc = "Register `REGION_PMS_CONSTRAIN_2` reader"]
pub type R = crate::R<RegionPmsConstrain2Spec>;
#[doc = "Register `REGION_PMS_CONSTRAIN_2` writer"]
pub type W = crate::W<RegionPmsConstrain2Spec>;
#[doc = "Field `REGION_PMS_CONSTRAIN_WORLD_1_AREA_0` reader - region_pms_constrain_world_1_area_0"]
pub type RegionPmsConstrainWorld1Area0R = crate::FieldReader;
#[doc = "Field `REGION_PMS_CONSTRAIN_WORLD_1_AREA_0` writer - region_pms_constrain_world_1_area_0"]
pub type RegionPmsConstrainWorld1Area0W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `REGION_PMS_CONSTRAIN_WORLD_1_AREA_1` reader - region_pms_constrain_world_1_area_1"]
pub type RegionPmsConstrainWorld1Area1R = crate::FieldReader;
#[doc = "Field `REGION_PMS_CONSTRAIN_WORLD_1_AREA_1` writer - region_pms_constrain_world_1_area_1"]
pub type RegionPmsConstrainWorld1Area1W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `REGION_PMS_CONSTRAIN_WORLD_1_AREA_2` reader - region_pms_constrain_world_1_area_2"]
pub type RegionPmsConstrainWorld1Area2R = crate::FieldReader;
#[doc = "Field `REGION_PMS_CONSTRAIN_WORLD_1_AREA_2` writer - region_pms_constrain_world_1_area_2"]
pub type RegionPmsConstrainWorld1Area2W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `REGION_PMS_CONSTRAIN_WORLD_1_AREA_3` reader - region_pms_constrain_world_1_area_3"]
pub type RegionPmsConstrainWorld1Area3R = crate::FieldReader;
#[doc = "Field `REGION_PMS_CONSTRAIN_WORLD_1_AREA_3` writer - region_pms_constrain_world_1_area_3"]
pub type RegionPmsConstrainWorld1Area3W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `REGION_PMS_CONSTRAIN_WORLD_1_AREA_4` reader - region_pms_constrain_world_1_area_4"]
pub type RegionPmsConstrainWorld1Area4R = crate::FieldReader;
#[doc = "Field `REGION_PMS_CONSTRAIN_WORLD_1_AREA_4` writer - region_pms_constrain_world_1_area_4"]
pub type RegionPmsConstrainWorld1Area4W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `REGION_PMS_CONSTRAIN_WORLD_1_AREA_5` reader - region_pms_constrain_world_1_area_5"]
pub type RegionPmsConstrainWorld1Area5R = crate::FieldReader;
#[doc = "Field `REGION_PMS_CONSTRAIN_WORLD_1_AREA_5` writer - region_pms_constrain_world_1_area_5"]
pub type RegionPmsConstrainWorld1Area5W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `REGION_PMS_CONSTRAIN_WORLD_1_AREA_6` reader - region_pms_constrain_world_1_area_6"]
pub type RegionPmsConstrainWorld1Area6R = crate::FieldReader;
#[doc = "Field `REGION_PMS_CONSTRAIN_WORLD_1_AREA_6` writer - region_pms_constrain_world_1_area_6"]
pub type RegionPmsConstrainWorld1Area6W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bits 0:1 - region_pms_constrain_world_1_area_0"]
    #[inline(always)]
    pub fn region_pms_constrain_world_1_area_0(&self) -> RegionPmsConstrainWorld1Area0R {
        RegionPmsConstrainWorld1Area0R::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 2:3 - region_pms_constrain_world_1_area_1"]
    #[inline(always)]
    pub fn region_pms_constrain_world_1_area_1(&self) -> RegionPmsConstrainWorld1Area1R {
        RegionPmsConstrainWorld1Area1R::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bits 4:5 - region_pms_constrain_world_1_area_2"]
    #[inline(always)]
    pub fn region_pms_constrain_world_1_area_2(&self) -> RegionPmsConstrainWorld1Area2R {
        RegionPmsConstrainWorld1Area2R::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bits 6:7 - region_pms_constrain_world_1_area_3"]
    #[inline(always)]
    pub fn region_pms_constrain_world_1_area_3(&self) -> RegionPmsConstrainWorld1Area3R {
        RegionPmsConstrainWorld1Area3R::new(((self.bits >> 6) & 3) as u8)
    }
    #[doc = "Bits 8:9 - region_pms_constrain_world_1_area_4"]
    #[inline(always)]
    pub fn region_pms_constrain_world_1_area_4(&self) -> RegionPmsConstrainWorld1Area4R {
        RegionPmsConstrainWorld1Area4R::new(((self.bits >> 8) & 3) as u8)
    }
    #[doc = "Bits 10:11 - region_pms_constrain_world_1_area_5"]
    #[inline(always)]
    pub fn region_pms_constrain_world_1_area_5(&self) -> RegionPmsConstrainWorld1Area5R {
        RegionPmsConstrainWorld1Area5R::new(((self.bits >> 10) & 3) as u8)
    }
    #[doc = "Bits 12:13 - region_pms_constrain_world_1_area_6"]
    #[inline(always)]
    pub fn region_pms_constrain_world_1_area_6(&self) -> RegionPmsConstrainWorld1Area6R {
        RegionPmsConstrainWorld1Area6R::new(((self.bits >> 12) & 3) as u8)
    }
}
impl W {
    #[doc = "Bits 0:1 - region_pms_constrain_world_1_area_0"]
    #[inline(always)]
    pub fn region_pms_constrain_world_1_area_0(
        &mut self,
    ) -> RegionPmsConstrainWorld1Area0W<'_, RegionPmsConstrain2Spec> {
        RegionPmsConstrainWorld1Area0W::new(self, 0)
    }
    #[doc = "Bits 2:3 - region_pms_constrain_world_1_area_1"]
    #[inline(always)]
    pub fn region_pms_constrain_world_1_area_1(
        &mut self,
    ) -> RegionPmsConstrainWorld1Area1W<'_, RegionPmsConstrain2Spec> {
        RegionPmsConstrainWorld1Area1W::new(self, 2)
    }
    #[doc = "Bits 4:5 - region_pms_constrain_world_1_area_2"]
    #[inline(always)]
    pub fn region_pms_constrain_world_1_area_2(
        &mut self,
    ) -> RegionPmsConstrainWorld1Area2W<'_, RegionPmsConstrain2Spec> {
        RegionPmsConstrainWorld1Area2W::new(self, 4)
    }
    #[doc = "Bits 6:7 - region_pms_constrain_world_1_area_3"]
    #[inline(always)]
    pub fn region_pms_constrain_world_1_area_3(
        &mut self,
    ) -> RegionPmsConstrainWorld1Area3W<'_, RegionPmsConstrain2Spec> {
        RegionPmsConstrainWorld1Area3W::new(self, 6)
    }
    #[doc = "Bits 8:9 - region_pms_constrain_world_1_area_4"]
    #[inline(always)]
    pub fn region_pms_constrain_world_1_area_4(
        &mut self,
    ) -> RegionPmsConstrainWorld1Area4W<'_, RegionPmsConstrain2Spec> {
        RegionPmsConstrainWorld1Area4W::new(self, 8)
    }
    #[doc = "Bits 10:11 - region_pms_constrain_world_1_area_5"]
    #[inline(always)]
    pub fn region_pms_constrain_world_1_area_5(
        &mut self,
    ) -> RegionPmsConstrainWorld1Area5W<'_, RegionPmsConstrain2Spec> {
        RegionPmsConstrainWorld1Area5W::new(self, 10)
    }
    #[doc = "Bits 12:13 - region_pms_constrain_world_1_area_6"]
    #[inline(always)]
    pub fn region_pms_constrain_world_1_area_6(
        &mut self,
    ) -> RegionPmsConstrainWorld1Area6W<'_, RegionPmsConstrain2Spec> {
        RegionPmsConstrainWorld1Area6W::new(self, 12)
    }
}
#[doc = "SENSITIVE_REGION_PMS_CONSTRAIN_2_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`region_pms_constrain_2::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`region_pms_constrain_2::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RegionPmsConstrain2Spec;
impl crate::RegisterSpec for RegionPmsConstrain2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`region_pms_constrain_2::R`](R) reader structure"]
impl crate::Readable for RegionPmsConstrain2Spec {}
#[doc = "`write(|w| ..)` method takes [`region_pms_constrain_2::W`](W) writer structure"]
impl crate::Writable for RegionPmsConstrain2Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets REGION_PMS_CONSTRAIN_2 to value 0x3fff"]
impl crate::Resettable for RegionPmsConstrain2Spec {
    const RESET_VALUE: u32 = 0x3fff;
}
