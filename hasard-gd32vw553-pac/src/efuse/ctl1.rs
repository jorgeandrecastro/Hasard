#[doc = "Register `ctl1` reader"]
pub type R = crate::R<Ctl1Spec>;
#[doc = "Register `ctl1` writer"]
pub type W = crate::W<Ctl1Spec>;
#[doc = "Field `ndbg` reader - < debugging permission setting"]
pub type NdbgR = crate::BitReader;
#[doc = "Field `ndbg` writer - < debugging permission setting"]
pub type NdbgW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `rotlk` reader - < EFUSE_ROTPKKEY register lock bit"]
pub type RotlkR = crate::BitReader;
#[doc = "Field `rotlk` writer - < EFUSE_ROTPKKEY register lock bit"]
pub type RotlkW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `vfimg` reader - < verify firmware image"]
pub type VfimgR = crate::BitReader;
#[doc = "Field `vfimg` writer - < verify firmware image"]
pub type VfimgW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `vfcert` reader - < verify firmware certificate"]
pub type VfcertR = crate::BitReader;
#[doc = "Field `vfcert` writer - < verify firmware certificate"]
pub type VfcertW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 1 - < debugging permission setting"]
    #[inline(always)]
    pub fn ndbg(&self) -> NdbgR {
        NdbgR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - < EFUSE_ROTPKKEY register lock bit"]
    #[inline(always)]
    pub fn rotlk(&self) -> RotlkR {
        RotlkR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 6 - < verify firmware image"]
    #[inline(always)]
    pub fn vfimg(&self) -> VfimgR {
        VfimgR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - < verify firmware certificate"]
    #[inline(always)]
    pub fn vfcert(&self) -> VfcertR {
        VfcertR::new(((self.bits >> 7) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 1 - < debugging permission setting"]
    #[inline(always)]
    pub fn ndbg(&mut self) -> NdbgW<'_, Ctl1Spec> {
        NdbgW::new(self, 1)
    }
    #[doc = "Bit 2 - < EFUSE_ROTPKKEY register lock bit"]
    #[inline(always)]
    pub fn rotlk(&mut self) -> RotlkW<'_, Ctl1Spec> {
        RotlkW::new(self, 2)
    }
    #[doc = "Bit 6 - < verify firmware image"]
    #[inline(always)]
    pub fn vfimg(&mut self) -> VfimgW<'_, Ctl1Spec> {
        VfimgW::new(self, 6)
    }
    #[doc = "Bit 7 - < verify firmware certificate"]
    #[inline(always)]
    pub fn vfcert(&mut self) -> VfcertW<'_, Ctl1Spec> {
        VfcertW::new(self, 7)
    }
}
#[doc = "< EFUSE control 1 register\n\nYou can [`read`](crate::Reg::read) this register and get [`ctl1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctl1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ctl1Spec;
impl crate::RegisterSpec for Ctl1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ctl1::R`](R) reader structure"]
impl crate::Readable for Ctl1Spec {}
#[doc = "`write(|w| ..)` method takes [`ctl1::W`](W) writer structure"]
impl crate::Writable for Ctl1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ctl1 to value 0"]
impl crate::Resettable for Ctl1Spec {}
