#[doc = "Register `statc` reader"]
pub type R = crate::R<StatcSpec>;
#[doc = "Register `statc` writer"]
pub type W = crate::W<StatcSpec>;
#[doc = "Field `terrc` reader - < clear transfer error flag"]
pub type TerrcR = crate::BitReader;
#[doc = "Field `terrc` writer - < clear transfer error flag"]
pub type TerrcW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tcc` reader - < clear transfer complete flag"]
pub type TccR = crate::BitReader;
#[doc = "Field `tcc` writer - < clear transfer complete flag"]
pub type TccW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `rpmfc` reader - < clear read polling mode match flag"]
pub type RpmfcR = crate::BitReader;
#[doc = "Field `rpmfc` writer - < clear read polling mode match flag"]
pub type RpmfcW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tmoutc` reader - < clear timeout flag"]
pub type TmoutcR = crate::BitReader;
#[doc = "Field `tmoutc` writer - < clear timeout flag"]
pub type TmoutcW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - < clear transfer error flag"]
    #[inline(always)]
    pub fn terrc(&self) -> TerrcR {
        TerrcR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - < clear transfer complete flag"]
    #[inline(always)]
    pub fn tcc(&self) -> TccR {
        TccR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 3 - < clear read polling mode match flag"]
    #[inline(always)]
    pub fn rpmfc(&self) -> RpmfcR {
        RpmfcR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - < clear timeout flag"]
    #[inline(always)]
    pub fn tmoutc(&self) -> TmoutcR {
        TmoutcR::new(((self.bits >> 4) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - < clear transfer error flag"]
    #[inline(always)]
    pub fn terrc(&mut self) -> TerrcW<'_, StatcSpec> {
        TerrcW::new(self, 0)
    }
    #[doc = "Bit 1 - < clear transfer complete flag"]
    #[inline(always)]
    pub fn tcc(&mut self) -> TccW<'_, StatcSpec> {
        TccW::new(self, 1)
    }
    #[doc = "Bit 3 - < clear read polling mode match flag"]
    #[inline(always)]
    pub fn rpmfc(&mut self) -> RpmfcW<'_, StatcSpec> {
        RpmfcW::new(self, 3)
    }
    #[doc = "Bit 4 - < clear timeout flag"]
    #[inline(always)]
    pub fn tmoutc(&mut self) -> TmoutcW<'_, StatcSpec> {
        TmoutcW::new(self, 4)
    }
}
#[doc = "< QSPI status clear register\n\nYou can [`read`](crate::Reg::read) this register and get [`statc::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`statc::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct StatcSpec;
impl crate::RegisterSpec for StatcSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`statc::R`](R) reader structure"]
impl crate::Readable for StatcSpec {}
#[doc = "`write(|w| ..)` method takes [`statc::W`](W) writer structure"]
impl crate::Writable for StatcSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets statc to value 0"]
impl crate::Resettable for StatcSpec {}
