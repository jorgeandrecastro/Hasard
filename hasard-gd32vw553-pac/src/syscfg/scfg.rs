#[doc = "Register `scfg` reader"]
pub type R = crate::R<ScfgSpec>;
#[doc = "Register `scfg` writer"]
pub type W = crate::W<ScfgSpec>;
#[doc = "Field `sownsel` reader - < control the ownership of the shared 32K SRAM"]
pub type SownselR = crate::BitReader;
#[doc = "Field `sownsel` writer - < control the ownership of the shared 32K SRAM"]
pub type SownselW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - < control the ownership of the shared 32K SRAM"]
    #[inline(always)]
    pub fn sownsel(&self) -> SownselR {
        SownselR::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - < control the ownership of the shared 32K SRAM"]
    #[inline(always)]
    pub fn sownsel(&mut self) -> SownselW<'_, ScfgSpec> {
        SownselW::new(self, 0)
    }
}
#[doc = "< SYSCFG shared SRAM configuration register\n\nYou can [`read`](crate::Reg::read) this register and get [`scfg::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`scfg::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ScfgSpec;
impl crate::RegisterSpec for ScfgSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`scfg::R`](R) reader structure"]
impl crate::Readable for ScfgSpec {}
#[doc = "`write(|w| ..)` method takes [`scfg::W`](W) writer structure"]
impl crate::Writable for ScfgSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets scfg to value 0"]
impl crate::Resettable for ScfgSpec {}
