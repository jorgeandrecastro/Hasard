#[doc = "Register `ovsampctl` reader"]
pub type R = crate::R<OvsampctlSpec>;
#[doc = "Register `ovsampctl` writer"]
pub type W = crate::W<OvsampctlSpec>;
#[doc = "Field `ovsen` reader - < oversampling enable"]
pub type OvsenR = crate::BitReader;
#[doc = "Field `ovsen` writer - < oversampling enable"]
pub type OvsenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ovsr` reader - < oversampling ratio"]
pub type OvsrR = crate::FieldReader;
#[doc = "Field `ovsr` writer - < oversampling ratio"]
pub type OvsrW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `ovss` reader - < oversampling shift"]
pub type OvssR = crate::FieldReader;
#[doc = "Field `ovss` writer - < oversampling shift"]
pub type OvssW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `tovs` reader - < triggered oversampling"]
pub type TovsR = crate::BitReader;
#[doc = "Field `tovs` writer - < triggered oversampling"]
pub type TovsW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - < oversampling enable"]
    #[inline(always)]
    pub fn ovsen(&self) -> OvsenR {
        OvsenR::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 2:4 - < oversampling ratio"]
    #[inline(always)]
    pub fn ovsr(&self) -> OvsrR {
        OvsrR::new(((self.bits >> 2) & 7) as u8)
    }
    #[doc = "Bits 5:8 - < oversampling shift"]
    #[inline(always)]
    pub fn ovss(&self) -> OvssR {
        OvssR::new(((self.bits >> 5) & 0x0f) as u8)
    }
    #[doc = "Bit 9 - < triggered oversampling"]
    #[inline(always)]
    pub fn tovs(&self) -> TovsR {
        TovsR::new(((self.bits >> 9) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - < oversampling enable"]
    #[inline(always)]
    pub fn ovsen(&mut self) -> OvsenW<'_, OvsampctlSpec> {
        OvsenW::new(self, 0)
    }
    #[doc = "Bits 2:4 - < oversampling ratio"]
    #[inline(always)]
    pub fn ovsr(&mut self) -> OvsrW<'_, OvsampctlSpec> {
        OvsrW::new(self, 2)
    }
    #[doc = "Bits 5:8 - < oversampling shift"]
    #[inline(always)]
    pub fn ovss(&mut self) -> OvssW<'_, OvsampctlSpec> {
        OvssW::new(self, 5)
    }
    #[doc = "Bit 9 - < triggered oversampling"]
    #[inline(always)]
    pub fn tovs(&mut self) -> TovsW<'_, OvsampctlSpec> {
        TovsW::new(self, 9)
    }
}
#[doc = "< ADC oversampling control register\n\nYou can [`read`](crate::Reg::read) this register and get [`ovsampctl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ovsampctl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct OvsampctlSpec;
impl crate::RegisterSpec for OvsampctlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ovsampctl::R`](R) reader structure"]
impl crate::Readable for OvsampctlSpec {}
#[doc = "`write(|w| ..)` method takes [`ovsampctl::W`](W) writer structure"]
impl crate::Writable for OvsampctlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ovsampctl to value 0"]
impl crate::Resettable for OvsampctlSpec {}
