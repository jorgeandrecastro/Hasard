#[doc = "Register `pll` reader"]
pub type R = crate::R<PllSpec>;
#[doc = "Register `pll` writer"]
pub type W = crate::W<PllSpec>;
#[doc = "Field `plldigsel` reader - < PLLDIG clock source selection"]
pub type PlldigselR = crate::BitReader;
#[doc = "Field `plldigsel` writer - < PLLDIG clock source selection"]
pub type PlldigselW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 15 - < PLLDIG clock source selection"]
    #[inline(always)]
    pub fn plldigsel(&self) -> PlldigselR {
        PlldigselR::new(((self.bits >> 15) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 15 - < PLLDIG clock source selection"]
    #[inline(always)]
    pub fn plldigsel(&mut self) -> PlldigselW<'_, PllSpec> {
        PlldigselW::new(self, 15)
    }
}
#[doc = "< PLL register\n\nYou can [`read`](crate::Reg::read) this register and get [`pll::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pll::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PllSpec;
impl crate::RegisterSpec for PllSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pll::R`](R) reader structure"]
impl crate::Readable for PllSpec {}
#[doc = "`write(|w| ..)` method takes [`pll::W`](W) writer structure"]
impl crate::Writable for PllSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets pll to value 0"]
impl crate::Resettable for PllSpec {}
